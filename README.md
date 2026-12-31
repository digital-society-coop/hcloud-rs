# digitalsociety-coop/hcloud-openapi

An unofficial Rust crate for working with the [Hetzner Cloud API](https://docs.hetzner.cloud/).

Currently, the crate is fully generated from the [official Hetzner Cloud OpenAPI spec][spec] using [progenitor] (with a simple [conversion] from OpenAPI 3.1 to OpenAPI 3.0).

See [examples/usage.rs] for basic usage.

[spec]: https://docs.hetzner.cloud/cloud.spec.json
[progenitor]: https://github.com/oxidecomputer/progenitor
[conversion]: ./build/oai31to30.jq
