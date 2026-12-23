---
paths:
  - "src-tauri/**/*.rs"
---

# Rust changes

Before committing a change to Rust, run from the repo root the Rust checks
`checks.yml` runs:

- `cargo fmt --manifest-path src-tauri/Cargo.toml --check`
- `cargo clippy --manifest-path src-tauri/Cargo.toml --workspace --all-targets --locked -- -D warnings`
- `cargo test --manifest-path src-tauri/Cargo.toml --workspace --locked`

Clippy and the tests passing say nothing about formatting, and CI checks the
format on the Linux leg only (*Format* in `checks.yml`): a slip shows as one
red job among green ones, after the push.
