use std::env;

use anyhow::Context;
use reqwest::header;

const HCLOUD_BASE_URL: &str = "https://api.hetzner.cloud/v1";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let hcloud_token = env::var("HCLOUD_TOKEN").context("missing HCLOUD_TOKEN")?;

    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        header::AUTHORIZATION,
        format!("Bearer {hcloud_token}")
            .parse()
            .context("invalid HCLOUD_TOKEN")?,
    );

    let client = reqwest::ClientBuilder::new()
        .default_headers(headers)
        .https_only(true)
        .build()
        .context("failed to build client")?;

    let hcloud = hcloud_openapi::Client::new_with_client(HCLOUD_BASE_URL, client);

    let server_types = hcloud
        .list_server_types(None, None, None, None)
        .await
        .context("failed to list server types")?;

    println!("{server_types:#?}");

    Ok(())
}
