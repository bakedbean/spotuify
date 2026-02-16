use crate::api::{CurrentlyPlaying, Playlist, Track};

#[derive(Debug, Clone, PartialEq)]
pub enum AppMode {
    Normal,
    Search,
    Playlists,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ViewMode {
    NowPlaying,
    Playlists,
    Search,
}

pub struct AppState {
    pub mode: AppMode,
    pub view: ViewMode,
    pub current_playback: Option<CurrentlyPlaying>,
    pub playlists: Vec<Playlist>,
    pub selected_playlist_index: usize,
    pub playlist_tracks: Vec<Track>,
    pub selected_track_index: usize,
    pub search_query: String,
    pub search_results: Vec<Track>,
    pub selected_search_index: usize,
    pub volume: u8,
    pub should_quit: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            mode: AppMode::Normal,
            view: ViewMode::NowPlaying,
            current_playback: None,
            playlists: Vec::new(),
            selected_playlist_index: 0,
            playlist_tracks: Vec::new(),
            selected_track_index: 0,
            search_query: String::new(),
            search_results: Vec::new(),
            selected_search_index: 0,
            volume: 50,
            should_quit: false,
        }
    }
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next_playlist(&mut self) {
        if !self.playlists.is_empty() {
            self.selected_playlist_index = (self.selected_playlist_index + 1) % self.playlists.len();
        }
    }

    pub fn previous_playlist(&mut self) {
        if !self.playlists.is_empty() {
            if self.selected_playlist_index == 0 {
                self.selected_playlist_index = self.playlists.len() - 1;
            } else {
                self.selected_playlist_index -= 1;
            }
        }
    }

    pub fn next_track(&mut self) {
        let tracks = match self.view {
            ViewMode::Playlists => &self.playlist_tracks,
            ViewMode::Search => &self.search_results,
            _ => return,
        };

        if !tracks.is_empty() {
            let index = match self.view {
                ViewMode::Playlists => &mut self.selected_track_index,
                ViewMode::Search => &mut self.selected_search_index,
                _ => return,
            };
            *index = (*index + 1) % tracks.len();
        }
    }

    pub fn previous_track(&mut self) {
        let tracks = match self.view {
            ViewMode::Playlists => &self.playlist_tracks,
            ViewMode::Search => &self.search_results,
            _ => return,
        };

        if !tracks.is_empty() {
            let index = match self.view {
                ViewMode::Playlists => &mut self.selected_track_index,
                ViewMode::Search => &mut self.selected_search_index,
                _ => return,
            };

            if *index == 0 {
                *index = tracks.len() - 1;
            } else {
                *index -= 1;
            }
        }
    }

    pub fn increase_volume(&mut self) {
        self.volume = (self.volume + 10).min(100);
    }

    pub fn decrease_volume(&mut self) {
        self.volume = self.volume.saturating_sub(10);
    }
}
