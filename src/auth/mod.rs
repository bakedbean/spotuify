use anyhow::{Context, Result};
use oauth2::{
    AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, PkceCodeChallenge,
    RedirectUrl, Scope, TokenResponse, TokenUrl,
};
use oauth2::basic::BasicClient;
use oauth2::reqwest::async_http_client;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use url::Url;

use crate::config::{Config, TokenCache};

pub struct SpotifyAuth {
    client: BasicClient,
}

impl SpotifyAuth {
    pub fn new(config: &Config) -> Result<Self> {
        let client = BasicClient::new(
            ClientId::new(config.client_id.clone()),
            Some(ClientSecret::new(config.client_secret.clone())),
            AuthUrl::new("https://accounts.spotify.com/authorize".to_string())?,
            Some(TokenUrl::new("https://accounts.spotify.com/api/token".to_string())?),
        )
        .set_redirect_uri(RedirectUrl::new(config.redirect_uri.clone())?);

        Ok(Self { client })
    }

    pub async fn authenticate(&self) -> Result<TokenCache> {
        let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

        let (auth_url, csrf_token) = self
            .client
            .authorize_url(CsrfToken::new_random)
            .add_scope(Scope::new("user-read-playback-state".to_string()))
            .add_scope(Scope::new("user-modify-playback-state".to_string()))
            .add_scope(Scope::new("user-read-currently-playing".to_string()))
            .add_scope(Scope::new("playlist-read-private".to_string()))
            .add_scope(Scope::new("playlist-read-collaborative".to_string()))
            .add_scope(Scope::new("user-library-read".to_string()))
            .add_scope(Scope::new("user-top-read".to_string()))
            .set_pkce_challenge(pkce_challenge)
            .url();

        println!("Open this URL in your browser:\n{}\n", auth_url);

        let listener = TcpListener::bind("127.0.0.1:8888")
            .context("Failed to bind to localhost:8888")?;

        let (mut stream, _) = listener.accept()?;
        let mut reader = BufReader::new(&stream);

        let mut request_line = String::new();
        reader.read_line(&mut request_line)?;

        let redirect_url = request_line.split_whitespace().nth(1)
            .context("Failed to parse redirect URL")?;
        let url = Url::parse(&format!("http://localhost:8888{}", redirect_url))?;

        let code = url
            .query_pairs()
            .find(|(key, _)| key == "code")
            .map(|(_, value)| AuthorizationCode::new(value.to_string()))
            .context("Authorization code not found")?;

        let received_state = url
            .query_pairs()
            .find(|(key, _)| key == "state")
            .map(|(_, value)| CsrfToken::new(value.to_string()))
            .context("State not found")?;

        if received_state.secret() != csrf_token.secret() {
            anyhow::bail!("CSRF token mismatch");
        }

        let response = b"HTTP/1.1 200 OK\r\n\r\n<html><body>Authentication successful! You can close this window.</body></html>";
        stream.write_all(response)?;

        let token_result = self
            .client
            .exchange_code(code)
            .set_pkce_verifier(pkce_verifier)
            .request_async(async_http_client)
            .await?;

        let cache = TokenCache {
            access_token: token_result.access_token().secret().clone(),
            refresh_token: token_result.refresh_token().map(|t| t.secret().clone()),
            expires_at: token_result.expires_in().map(|d| {
                chrono::Utc::now().timestamp() + d.as_secs() as i64
            }),
        };

        cache.save()?;

        Ok(cache)
    }
}
