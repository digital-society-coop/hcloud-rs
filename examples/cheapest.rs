use std::env;

use anyhow::Context;
use hcloud::ServerTypeCriteria;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let hcloud_token = env::var("HCLOUD_TOKEN").context("missing HCLOUD_TOKEN")?;

    let mut args = env::args();
    let location = if args.len() < 2 {
        None
    } else if args.len() == 2 {
        args.next_back()
    } else {
        anyhow::bail!("usage: {} [location]", args.next().unwrap());
    };

    let hcloud = hcloud::client(&hcloud_token)?;

    let server_types = hcloud::list_all_pages!(hcloud.list_server_types(), server_types)
        .context("failed to list server types")?;

    let cheapest = ServerTypeCriteria {
        location: hcloud::ServerTypeLocationCriteria {
            name: location.as_deref(),
            ..Default::default()
        },
        ..Default::default()
    }
    .cheapest(&server_types);

    match (location, cheapest) {
        (None, None) => println!("No servers available in any location"),
        (None, Some((server_type, location))) => println!(
            "The cheapest available server is {} in {location}",
            server_type.name
        ),
        (Some(location), None) => println!("No server available in {location}"),
        (Some(location), Some((server_type, _))) => println!(
            "The cheapest server available in {location} is {}",
            server_type.name
        ),
    }

    Ok(())
}
