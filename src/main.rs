mod api;
mod auth;
mod config;
mod state;
mod ui;

use anyhow::Result;
use api::SpotifyClient;
use auth::SpotifyAuth;
use config::{Config, TokenCache};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use state::{AppMode, AppState, ViewMode};
use std::io;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::load()?;

    let access_token = if let Ok(Some(token_cache)) = TokenCache::load() {
        token_cache.access_token
    } else {
        println!("No cached token found. Starting authentication...\n");
        let auth = SpotifyAuth::new(&config)?;
        let token_cache = auth.authenticate().await?;
        println!("\nAuthentication successful!");
        token_cache.access_token
    };

    let client = SpotifyClient::new(access_token);

    let mut terminal = setup_terminal()?;
    let result = run_app(&mut terminal, client).await;
    restore_terminal(&mut terminal)?;

    if let Err(err) = result {
        eprintln!("Error: {:?}", err);
    }

    Ok(())
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    client: SpotifyClient,
) -> Result<()> {
    let mut state = AppState::new();

    loop {
        if let Ok(Some(playback)) = client.get_current_playback().await {
            state.current_playback = Some(playback);
        }

        terminal.draw(|f| ui::render(f, &state))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key_event(&mut state, &client, key.code).await?;
                }
            }
        }

        if state.should_quit {
            break;
        }
    }

    Ok(())
}

async fn handle_key_event(
    state: &mut AppState,
    client: &SpotifyClient,
    key: KeyCode,
) -> Result<()> {
    match state.mode {
        AppMode::Normal => handle_normal_mode(state, client, key).await?,
        AppMode::Search => handle_search_mode(state, client, key).await?,
        AppMode::Playlists => handle_playlists_mode(state, client, key).await?,
    }

    Ok(())
}

async fn handle_normal_mode(
    state: &mut AppState,
    client: &SpotifyClient,
    key: KeyCode,
) -> Result<()> {
    match key {
        KeyCode::Char('q') => state.should_quit = true,
        KeyCode::Char(' ') => {
            if let Some(playback) = &state.current_playback {
                if playback.is_playing {
                    client.pause().await?;
                } else {
                    client.play(None).await?;
                }
            }
        }
        KeyCode::Char('n') => {
            client.next().await?;
        }
        KeyCode::Char('p') => {
            client.previous().await?;
        }
        KeyCode::Char('+') | KeyCode::Char('=') => {
            state.increase_volume();
            client.set_volume(state.volume).await?;
        }
        KeyCode::Char('-') | KeyCode::Char('_') => {
            state.decrease_volume();
            client.set_volume(state.volume).await?;
        }
        KeyCode::Char('/') => {
            state.mode = AppMode::Search;
            state.view = ViewMode::Search;
            state.search_query.clear();
            state.search_results.clear();
        }
        KeyCode::Char('l') => {
            state.mode = AppMode::Playlists;
            state.view = ViewMode::Playlists;
            if state.playlists.is_empty() {
                let playlists = client.get_playlists().await?;
                state.playlists = playlists.items;
            }
        }
        _ => {}
    }

    Ok(())
}

async fn handle_search_mode(
    state: &mut AppState,
    client: &SpotifyClient,
    key: KeyCode,
) -> Result<()> {
    match key {
        KeyCode::Esc => {
            state.mode = AppMode::Normal;
            state.view = ViewMode::NowPlaying;
        }
        KeyCode::Char(c) => {
            state.search_query.push(c);
            if !state.search_query.is_empty() {
                let results = client.search(&state.search_query).await?;
                if let Some(tracks) = results.tracks {
                    state.search_results = tracks.items;
                    state.selected_search_index = 0;
                }
            }
        }
        KeyCode::Backspace => {
            state.search_query.pop();
            if !state.search_query.is_empty() {
                let results = client.search(&state.search_query).await?;
                if let Some(tracks) = results.tracks {
                    state.search_results = tracks.items;
                }
            } else {
                state.search_results.clear();
            }
        }
        KeyCode::Up => {
            state.previous_track();
        }
        KeyCode::Down => {
            state.next_track();
        }
        KeyCode::Enter => {
            if let Some(track) = state.search_results.get(state.selected_search_index) {
                let uri = format!("spotify:track:{}", track.id);
                client.play(Some(uri)).await?;
            }
        }
        _ => {}
    }

    Ok(())
}

async fn handle_playlists_mode(
    state: &mut AppState,
    client: &SpotifyClient,
    key: KeyCode,
) -> Result<()> {
    match key {
        KeyCode::Esc => {
            state.mode = AppMode::Normal;
            state.view = ViewMode::NowPlaying;
        }
        KeyCode::Up => {
            state.previous_playlist();
        }
        KeyCode::Down => {
            state.next_playlist();
        }
        KeyCode::Enter => {
            if let Some(playlist) = state.playlists.get(state.selected_playlist_index) {
                let tracks = client.get_playlist_tracks(&playlist.id).await?;
                state.playlist_tracks = tracks.items.into_iter().map(|item| item.track).collect();
                state.selected_track_index = 0;
            }
        }
        KeyCode::Right => {
            if let Some(track) = state.playlist_tracks.get(state.selected_track_index) {
                let uri = format!("spotify:track:{}", track.id);
                client.play(Some(uri)).await?;
            }
        }
        KeyCode::Left => {
            state.previous_track();
        }
        _ => {}
    }

    Ok(())
}
