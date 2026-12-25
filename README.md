# just-damn

Zero dependencies. Just damn. And optionally a native DAMN popup.

```sh
cargo add just-damn
```

**Note:** The crates.io installation command works only after this package is published. Until then:

```toml
just-damn = { git = "https://github.com/smresponsibilities/Damn" }
```

```rust
assert_eq!(just_damn::damn(), "damn");
assert_eq!(just_damn::loud_damn(), "DAMN");
assert_eq!(just_damn::damn!(anything at all), "damn");
just_damn::say_damn();
just_damn::throw_damn_ui(); // launches a native dialog/notification if supported
```

`try_throw_damn_ui()` returns `std::io::Result<()>` to report launch failures. On Linux, install `zenity` or `xmessage`; `notify-send` is a non-modal fallback. Launching does not guarantee a graphical session is available.

[Endless DAMNs website](https://smresponsibilities.github.io/Damn/).

Run `cargo test`, `cargo fmt --all -- --check`, and `cargo clippy --all-targets -- -D warnings` before publishing.

MIT licensed.
