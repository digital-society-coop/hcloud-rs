target := `mktemp -d`

regenerate:
    curl -L https://docs.hetzner.cloud/cloud.spec.json > build/hcloud.openapi31.json
    jq -f build/oai31to30.jq build/hcloud.openapi31.json > build/hcloud.openapi30.json
    cargo +nightly progenitor \
        -i build/hcloud.openapi30.json \
        -o "{{ target }}" \
        -n hcloud-openapi \
        -v 0.1.0 \
        --interface builder \
        --include-client true \
        --license-name MIT
    cp -R "{{ target }}/"* crates/hcloud-openapi
