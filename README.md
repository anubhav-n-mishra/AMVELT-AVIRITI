# AVIRITI

AVIRITI is a Windows-first personal browser for developers. The product goal is to use a model running on your machine to assist with browser workflows. This repository covers the personal edition.

The desktop preview contains a single browsing surface, an address bar, and Back, Forward, and Reload controls. The model integration, tabs, persistent profiles, and installers are planned.

## Run locally

Install [Rustup](https://rustup.rs/), the [Visual Studio C++ build tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the Windows SDK, and the [Evergreen WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Use a Windows x64 terminal from the repository root.

```powershell
rustup show active-toolchain
cargo run -p aviriti
```

The preview opens `https://example.com/`. Enter a full HTTP(S) URL or a hostname in the address field. To visit a local development server, include its scheme and port, for example `http://localhost:3000`.

## Repository guide

| Path | Purpose |
| --- | --- |
| [Desktop app](apps/desktop) | Rust window and WebView2 integration with a bundled toolbar |
| [Browser core](crates/browser-core) | Portable navigation policy and unit tests |
| [Architecture](docs/architecture.md) | Component boundaries and desktop design |
| [Product brief](docs/product.md) | Target workflows and milestone acceptance criteria |
| [Threat model](docs/threat-model.md) | Renderer and model boundaries |
| [Contributing](CONTRIBUTING.md) | Development setup, checks, and division of work |
| [Maintainer guide](docs/maintainers.md) | GitHub settings, ownership, and release preparation |
| [Security reporting](SECURITY.md) | Private vulnerability reporting |

The maintainer will publish licensing terms before soliciting public code contributions. The project is maintained in Anubhav Mishra’s personal repository.
