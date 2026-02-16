use anyhow::{Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub name: String,
    pub artists: Vec<Artist>,
    pub album: Album,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artist {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Album {
    pub id: String,
    pub name: String,
    pub images: Vec<Image>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Image {
    pub url: String,
    pub height: Option<u32>,
    pub width: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub is_active: bool,
    #[serde(rename = "type")]
    pub device_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentlyPlaying {
    pub item: Option<Track>,
    pub is_playing: bool,
    pub progress_ms: Option<u64>,
    pub device: Option<Device>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tracks: PlaylistTracks,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistTracks {
    pub total: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResults {
    pub tracks: Option<TracksSearchResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TracksSearchResult {
    pub items: Vec<Track>,
}

pub struct SpotifyClient {
    client: Client,
    access_token: String,
}

impl SpotifyClient {
    pub fn new(access_token: String) -> Self {
        Self {
            client: Client::new(),
            access_token,
        }
    }

    async fn get<T: for<'de> Deserialize<'de>>(&self, endpoint: &str) -> Result<T> {
        let url = format!("https://api.spotify.com/v1{}", endpoint);

        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.access_token)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            anyhow::bail!("API request failed: {} - {}", status, body);
        }

        response.json().await.context("Failed to parse response")
    }

    async fn put(&self, endpoint: &str, body: Option<serde_json::Value>) -> Result<()> {
        let url = format!("https://api.spotify.com/v1{}", endpoint);

        let mut request = self.client.put(&url).bearer_auth(&self.access_token);

        if let Some(body) = body {
            request = request.json(&body);
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            anyhow::bail!("API request failed: {} - {}", status, body);
        }

        Ok(())
    }

    async fn post(&self, endpoint: &str, body: Option<serde_json::Value>) -> Result<()> {
        let url = format!("https://api.spotify.com/v1{}", endpoint);

        let mut request = self.client.post(&url).bearer_auth(&self.access_token);

        if let Some(body) = body {
            request = request.json(&body);
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            anyhow::bail!("API request failed: {} - {}", status, body);
        }

        Ok(())
    }

    pub async fn get_current_playback(&self) -> Result<Option<CurrentlyPlaying>> {
        match self.get("/me/player/currently-playing").await {
            Ok(playback) => Ok(Some(playback)),
            Err(_) => Ok(None),
        }
    }

    pub async fn pause(&self) -> Result<()> {
        self.put("/me/player/pause", None).await
    }

    pub async fn play(&self, uri: Option<String>) -> Result<()> {
        let body = uri.map(|uri| {
            serde_json::json!({
                "uris": [uri]
            })
        });

        self.put("/me/player/play", body).await
    }

    pub async fn next(&self) -> Result<()> {
        self.post("/me/player/next", None).await
    }

    pub async fn previous(&self) -> Result<()> {
        self.post("/me/player/previous", None).await
    }

    pub async fn set_volume(&self, volume_percent: u8) -> Result<()> {
        self.put(
            &format!("/me/player/volume?volume_percent={}", volume_percent),
            None,
        )
        .await
    }

    pub async fn search(&self, query: &str) -> Result<SearchResults> {
        let encoded_query = urlencoding::encode(query);
        self.get(&format!("/search?q={}&type=track&limit=20", encoded_query))
            .await
    }

    pub async fn get_playlists(&self) -> Result<PlaylistsResponse> {
        self.get("/me/playlists?limit=50").await
    }

    pub async fn get_playlist_tracks(&self, playlist_id: &str) -> Result<PlaylistTracksResponse> {
        self.get(&format!("/playlists/{}/tracks", playlist_id))
            .await
    }
}

#[derive(Debug, Deserialize)]
pub struct PlaylistsResponse {
    pub items: Vec<Playlist>,
}

#[derive(Debug, Deserialize)]
pub struct PlaylistTracksResponse {
    pub items: Vec<PlaylistTrackItem>,
}

#[derive(Debug, Deserialize)]
pub struct PlaylistTrackItem {
    pub track: Track,
}
