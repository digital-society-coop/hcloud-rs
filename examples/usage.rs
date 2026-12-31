use std::{env, io};

use anyhow::Context;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let hcloud_token = env::var("HCLOUD_TOKEN").context("missing HCLOUD_TOKEN")?;

    let hcloud = hcloud::client(&hcloud_token)?;

    let server_types = hcloud
        .list_server_types()
        .send()
        .await
        .context("failed to list server types")?;

    serde_json::to_writer_pretty(io::stdout(), &server_types.server_types)
        .context("failed to write server_types to stdout")?;

    Ok(())
}
