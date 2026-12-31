use std::fmt;

use reqwest::header;

pub use hcloud_openapi as openapi;

const BASE_URL: &str = "https://api.hetzner.cloud/v1";

pub fn client(hcloud_token: &str) -> Result<openapi::Client, ClientError> {
    let mut headers = header::HeaderMap::new();
    headers.insert(
        header::AUTHORIZATION,
        format!("Bearer {hcloud_token}")
            .parse()
            .map_err(|error| ClientError {
                kind: ClientErrorKind::InvalidToken,
                error: Box::new(error),
            })?,
    );

    let client = reqwest::Client::builder()
        .default_headers(headers)
        .https_only(true)
        .build()
        .map_err(|error| ClientError {
            kind: ClientErrorKind::Builder,
            error: error.into(),
        })?;

    Ok(openapi::Client::new_with_client(BASE_URL, client))
}

#[derive(Debug)]
pub struct ClientError {
    kind: ClientErrorKind,
    error: Box<dyn std::error::Error + Send + Sync + 'static>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClientErrorKind {
    InvalidToken,
    Builder,
}

impl ClientError {
    pub fn kind(&self) -> ClientErrorKind {
        self.kind
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            ClientErrorKind::InvalidToken => write!(f, "invalid token: {}", self.error),
            ClientErrorKind::Builder => write!(f, "failed to build client"),
        }
    }
}

impl std::error::Error for ClientError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.error.as_ref())
    }
}
