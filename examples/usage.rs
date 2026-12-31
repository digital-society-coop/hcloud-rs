use std::env;

use anyhow::Context;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let hcloud_token = env::var("HCLOUD_TOKEN").context("missing HCLOUD_TOKEN")?;

    let hcloud = hcloud::client(&hcloud_token)?;

    let server_types = hcloud
        .list_server_types(None, None, None, None)
        .await
        .context("failed to list server types")?;

    println!("{server_types:#?}");

    Ok(())
}
