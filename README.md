# Spotify TUI

A Terminal User Interface for controlling Spotify, built with Rust and Ratatui.

## Features

- View currently playing track with playback status
- Play/pause, skip tracks, and control volume
- Browse and play from your playlists
- Search for tracks and play them
- Real-time playback information
- Keyboard-driven interface

## Prerequisites

- Rust and Cargo (install from [rustup.rs](https://rustup.rs))
- A Spotify Premium account
- A Spotify application (for API credentials)

## Setup

### 1. Create a Spotify Application

1. Go to the [Spotify Developer Dashboard](https://developer.spotify.com/dashboard)
2. Log in with your Spotify account
3. Click "Create app"
4. Fill in the details:
   - App name: Choose any name (e.g., "My Spotify TUI")
   - App description: Any description
   - Redirect URI: `http://localhost:8888/callback`
   - Which API/SDKs are you planning to use?: Select "Web API"
5. Accept the terms and click "Save"
6. Click "Settings" to view your Client ID and Client Secret

### 2. Configure the Application

Run the application once to generate the default configuration file:

```bash
cargo run
```

This will create a config file at:
- Linux: `~/.config/spotify_tui/config.toml`
- macOS: `~/Library/Application Support/spotify_tui/config.toml`
- Windows: `%APPDATA%\spotify_tui\config.toml`

Edit this file and add your Spotify credentials:

```toml
client_id = "your_client_id_here"
client_secret = "your_client_secret_here"
redirect_uri = "http://localhost:8888/callback"
```

### 3. Authenticate

Run the application again:

```bash
cargo run
```

The application will:
1. Open a browser with a Spotify authorization page
2. Ask you to log in and grant permissions
3. Redirect to localhost (you'll see a success message)
4. Save your authentication token for future use

The app will then launch, and you're ready to use it!

## Usage

### Keyboard Controls

#### Normal Mode (Default)
- `Space` - Play/Pause the current track
- `n` - Next track
- `p` - Previous track
- `+` or `=` - Increase volume
- `-` or `_` - Decrease volume
- `/` - Enter search mode
- `l` - View playlists
- `q` - Quit the application

#### Search Mode
- Type to search for tracks
- `Up`/`Down` - Navigate search results
- `Enter` - Play selected track
- `Esc` - Return to normal mode

#### Playlists Mode
- `Up`/`Down` - Navigate playlists
- `Enter` - Load tracks from selected playlist
- `Left`/`Right` - Navigate tracks (after loading playlist)
- `Right` or `Enter` on track - Play selected track
- `Esc` - Return to normal mode

## Building

To build the release version:

```bash
cargo build --release
```

The binary will be in `target/release/spotify_tui`.

## Troubleshooting

### Authentication Issues

If you encounter authentication errors:
1. Verify your Client ID and Client Secret are correct
2. Ensure the redirect URI in your Spotify app settings exactly matches `http://localhost:8888/callback`
3. Delete the token cache and re-authenticate:
   - Linux: `rm ~/.config/spotify_tui/tokens.json`
   - macOS: `rm ~/Library/Application\ Support/spotify_tui/tokens.json`
   - Windows: `del %APPDATA%\spotify_tui\tokens.json`

### API Errors

- Ensure you have Spotify Premium (required for playback control)
- Make sure Spotify is running on at least one device
- Check that you have granted all the requested permissions

### Build Issues

If you encounter build errors:
- Make sure you have the latest Rust version: `rustup update`
- Install required system dependencies (OpenSSL development files may be needed)

## Architecture

The application is organized into several modules:

- `api/` - Spotify Web API client with async requests
- `auth/` - OAuth 2.0 authentication flow with PKCE
- `config/` - Configuration and token management
- `state/` - Application state and navigation logic
- `ui/` - Ratatui-based terminal UI components
- `main.rs` - Application entry point and event loop

## License

MIT

## Acknowledgments

- Built with [Ratatui](https://github.com/ratatui-org/ratatui) for the TUI
- Uses [Spotify Web API](https://developer.spotify.com/documentation/web-api)
