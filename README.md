# just-damn

[![CI and Pages](https://github.com/smresponsibilities/Damn/actions/workflows/ci.yml/badge.svg)](https://github.com/smresponsibilities/Damn/actions/workflows/ci.yml)
[![Post-release acceptance](https://github.com/smresponsibilities/Damn/actions/workflows/post-release.yml/badge.svg)](https://github.com/smresponsibilities/Damn/actions/workflows/post-release.yml)
[![crates.io](https://img.shields.io/crates/v/just-damn.svg)](https://crates.io/crates/just-damn)

Zero-dependency Rust library and CLI: classic `damn`, stretched variants, text output, OS popup, and native fullscreen storm overlay.

[Try the interactive website](https://smresponsibilities.github.io/Damn/) · [GitHub releases](https://github.com/smresponsibilities/Damn/releases) · [Post-release runs and screenshot artifacts](https://github.com/smresponsibilities/Damn/actions/workflows/post-release.yml)

## Website preview

![Actual desktop browser screenshot captured by post-release CI](docs/screenshots/site-desktop.png)

This is a **website screenshot**, not a native desktop overlay screenshot. Post-release CI also uploads desktop, tablet, and mobile screenshots as downloadable artifacts. The image is generated from the real `site/` source in Chromium; the README image appears after the screenshot publishing job succeeds.

## Install (v0.2.1 candidate — not published)

Requires Rust/Cargo ([rustup.rs](https://rustup.rs/)):

```sh
cargo install just-damn
just-damn --version
just-damn --help
```

For a Rust project: `cargo add just-damn`. The v0.2.1 overlay is currently under review; these registry commands install the published version, not the PR candidate.

## Native overlay platform support (v0.2.1 candidate)

| Platform | Full-screen overlay | Text | Popup |
| --- | --- | --- | --- |
| Windows | Win32 layered GDI renderer; CI validation pending physical desktop acceptance | Supported | Supported |
| Linux | GTK3/Cairo (requires python3-gi, python3-gi-cairo, gir1.2-gtk-3.0); click-through fails closed when unavailable | Supported | zenity / notify-send |
| macOS | Unsupported; fails closed (use --text or --popup) | Supported | osascript |

The interactive website and its social preview are **browser renderings**, not native Windows/Linux desktop overlay screenshots. Native overlay PNGs are captured separately in CI artifacts.

## Run it locally

**Default fullscreen storm** (10 seconds unless changed):

```sh
just-damn --duration 5
```

**Opaque poster style, stretched uppercase words:**

```sh
just-damn --duration 4 --opaque --multi --loud --interval 180
```

**Transparent click-through** is the default; test clicking the application beneath the overlay. Press **Esc** to exit early. For an overlay that intercepts mouse clicks:

```sh
just-damn --duration 5 --block-clicks
```

**Terminal-only mode** (no graphical desktop required):

```sh
just-damn --text --random --count 3
just-damn --text --loud
just-damn --text --long-n
just-damn --text --multi --loud
```

**OS popup** (requires a supported desktop popup backend):

```sh
just-damn --popup --loud
```

**Additional options:** `--duration SECS`, `--interval MS`, `--min-size PX`, `--max-size PX`, `--max-hits N`, `--opaque`, `--block-clicks`, `--no-esc`, `--classic`, `--long-n`, `--multi`, `--random`, `--loud`, `--lower`, `--count N`. `--duration 0` is a no-op smoke check.

### Platform notes

- **Windows:** Native Win32 fullscreen overlay. CI tests timed exit, click-through window styles, blocking mode, and synthetic Escape. Physical mouse click-through and appearance should still be checked locally.
- **Linux:** Requires a graphical session. GTK3/PyGObject/Cairo support is used for native transparent overlay; if unavailable, the fallback is limited and fails closed when click-through cannot be supported. CI verifies clean failure without a display.
- **macOS:** Source includes a native backend, but macOS is **not included** in the requested post-release acceptance matrix. Treat macOS as unverified until tested on a Mac.

If an overlay looks wrong, run `just-damn --text --loud` first to isolate CLI installation from desktop integration. Do not use `--no-esc` while manually testing a fullscreen overlay unless you have a reliable way to terminate the process.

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

## Verify from source

```sh
git clone https://github.com/smresponsibilities/Damn.git
cd Damn
cargo fmt --all -- --check
cargo test -- --nocapture
cargo clippy --all-targets -- -D warnings
cargo package --list
cargo publish --dry-run
cargo run --release -- --duration 5
```

[CI and Pages](https://github.com/smresponsibilities/Damn/actions/workflows/ci.yml) tests source on Linux and Windows and captures browser device screenshots. [Post-release acceptance](https://github.com/smresponsibilities/Damn/actions/workflows/post-release.yml) separately installs the **published crates.io package**, compiles a fresh registry consumer on Linux and Windows, verifies public endpoints, and captures real website screenshots. Download screenshot artifacts from a successful run; screenshots are evidence of the website, **not proof of native overlay rendering**.

MIT licensed.
