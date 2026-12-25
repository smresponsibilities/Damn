# just-damn

Zero-dependency Rust library and CLI. Classic `damn`, stretched `damnnnnn`, `ddaaammmnnnn`, or a native OS popup.

[Interactive kinetic typography website](https://smresponsibilities.github.io/Damn/)

## Install

After publication on crates.io:

```sh
cargo add just-damn
cargo install just-damn
```

Before publication, use `just-damn = { git = "https://github.com/smresponsibilities/Damn" }` as a library dependency, or `cargo install --git https://github.com/smresponsibilities/Damn` for the CLI.

## CLI

```sh
just-damn
just-damn --loud
just-damn --long-n
just-damn --multi --loud
just-damn --random --count 5
just-damn --visual --loud
just-damn --help
```

Visual mode requires a graphical session and an available OS dialog/notification backend.

## Library

```rust
use just_damn::{damn, loud_damn, damn_long_n, damn_multi_letters, trigger_damn, DamnMode, DamnVariant};

fn main() {
    assert_eq!(damn(), "damn");
    assert_eq!(loud_damn(), "DAMN");
    assert_eq!(just_damn::damn!(), "damn");
    println!("{}", damn_long_n());
    println!("{}", damn_multi_letters());
    trigger_damn(DamnMode::Text, DamnVariant::Random, true).unwrap();
}
```

## Verification

```sh
cargo fmt --all -- --check
cargo test -- --nocapture
cargo clippy --all-targets -- -D warnings
cargo publish --dry-run
```

MIT licensed.
