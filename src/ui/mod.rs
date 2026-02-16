use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};

use crate::state::{AppState, AppMode, ViewMode};

pub fn render(frame: &mut Frame, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(5),
            Constraint::Length(3),
        ])
        .split(frame.area());

    render_header(frame, chunks[0]);
    render_main_content(frame, chunks[1], state);
    render_now_playing(frame, chunks[2], state);
    render_controls(frame, chunks[3], state);
}

fn render_header(frame: &mut Frame, area: Rect) {
    let title = Paragraph::new("Spotify TUI")
        .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(title, area);
}

fn render_main_content(frame: &mut Frame, area: Rect, state: &AppState) {
    match state.view {
        ViewMode::NowPlaying => render_now_playing_view(frame, area, state),
        ViewMode::Playlists => render_playlists_view(frame, area, state),
        ViewMode::Search => render_search_view(frame, area, state),
    }
}

fn render_now_playing_view(frame: &mut Frame, area: Rect, state: &AppState) {
    let text = if let Some(playback) = &state.current_playback {
        if let Some(track) = &playback.item {
            let artists = track
                .artists
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");

            let status = if playback.is_playing {
                "Playing"
            } else {
                "Paused"
            };

            let progress = if let Some(progress_ms) = playback.progress_ms {
                let progress_sec = progress_ms / 1000;
                let duration_sec = track.duration_ms / 1000;
                format!(
                    "\n\nProgress: {}:{:02} / {}:{:02}",
                    progress_sec / 60,
                    progress_sec % 60,
                    duration_sec / 60,
                    duration_sec % 60
                )
            } else {
                String::new()
            };

            format!(
                "Status: {}\n\nTrack: {}\nArtist: {}\nAlbum: {}{}",
                status, track.name, artists, track.album.name, progress
            )
        } else {
            "No track currently playing".to_string()
        }
    } else {
        "No playback information available".to_string()
    };

    let paragraph = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title("Now Playing"))
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
}

fn render_playlists_view(frame: &mut Frame, area: Rect, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);

    let playlists: Vec<ListItem> = state
        .playlists
        .iter()
        .enumerate()
        .map(|(i, playlist)| {
            let style = if i == state.selected_playlist_index {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(playlist.name.clone()).style(style)
        })
        .collect();

    let playlist_list = List::new(playlists)
        .block(Block::default().borders(Borders::ALL).title("Playlists"));

    frame.render_widget(playlist_list, chunks[0]);

    let tracks: Vec<ListItem> = state
        .playlist_tracks
        .iter()
        .enumerate()
        .map(|(i, track)| {
            let artists = track
                .artists
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");

            let style = if i == state.selected_track_index {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(format!("{} - {}", track.name, artists)).style(style)
        })
        .collect();

    let track_list = List::new(tracks)
        .block(Block::default().borders(Borders::ALL).title("Tracks"));

    frame.render_widget(track_list, chunks[1]);
}

fn render_search_view(frame: &mut Frame, area: Rect, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    let query_text = if state.mode == AppMode::Search {
        format!("{}_", state.search_query)
    } else {
        state.search_query.clone()
    };

    let search_input = Paragraph::new(query_text)
        .block(Block::default().borders(Borders::ALL).title("Search"));

    frame.render_widget(search_input, chunks[0]);

    let results: Vec<ListItem> = state
        .search_results
        .iter()
        .enumerate()
        .map(|(i, track)| {
            let artists = track
                .artists
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");

            let style = if i == state.selected_search_index {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(format!("{} - {}", track.name, artists)).style(style)
        })
        .collect();

    let results_list = List::new(results)
        .block(Block::default().borders(Borders::ALL).title("Results"));

    frame.render_widget(results_list, chunks[1]);
}

fn render_now_playing(frame: &mut Frame, area: Rect, state: &AppState) {
    let text = if let Some(playback) = &state.current_playback {
        if let Some(track) = &playback.item {
            let artists = track
                .artists
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");

            format!("{} - {}", track.name, artists)
        } else {
            "No track playing".to_string()
        }
    } else {
        "No playback info".to_string()
    };

    let paragraph = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title("Currently Playing"))
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
}

fn render_controls(frame: &mut Frame, area: Rect, state: &AppState) {
    let help_text = match state.mode {
        AppMode::Normal => {
            "Space: Play/Pause | n: Next | p: Previous | +/-: Volume | /: Search | l: Playlists | q: Quit"
        }
        AppMode::Search => {
            "Type to search | Enter: Play | Esc: Cancel | \u{2191}/\u{2193}: Navigate"
        }
        AppMode::Playlists => {
            "Enter: Load playlist | \u{2191}/\u{2193}: Navigate | \u{2190}/\u{2192}: Switch pane | Esc: Back"
        }
    };

    let controls = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL).title("Controls"))
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });

    frame.render_widget(controls, area);
}
