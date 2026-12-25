# damn

**Blazingly fast. Memory-safe. Zero dependencies. Just damn.**

```sh
cargo add damn
```

> The install command works after the crate is published to crates.io. Until then, use a Git dependency.

```toml
damn = { git = "https://github.com/smresponsibilities/Damn" }
```

```rust
assert_eq!(damn::damn(), "damn");
assert_eq!(damn::loud_damn(), "DAMN");
assert_eq!(damn::damn!(literally anything), "damn");
damn::say_damn();
```

## Website

[Smash some DAMNs](https://smresponsibilities.github.io/Damn/).

## Development

```sh
cargo test
cargo test --doc
cargo clippy --all-targets -- -D warnings
```

MIT licensed. No dependencies. No promises beyond damn.
