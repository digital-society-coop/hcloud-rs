# digitalsociety-coop/hcloud-openapi

Unofficial Rust crates for working with the [Hetzner Cloud API](https://docs.hetzner.cloud/).

The `hcloud-openapi` crate is fully generated from the [official Hetzner Cloud OpenAPI spec][spec] using [progenitor] (with a simple [conversion] from OpenAPI 3.1 to OpenAPI 3.0).

The `hcloud` crate offers a convenient entrypoint and may grow some higher level features.

See [examples/usage.rs] for basic usage.

[spec]: https://docs.hetzner.cloud/cloud.spec.json
[progenitor]: https://github.com/oxidecomputer/progenitor
[conversion]: ./build/oai31to30.jq
