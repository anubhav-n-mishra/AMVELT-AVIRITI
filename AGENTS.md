# Working on AVIRITI

Read [the product brief](docs/product.md) and [the architecture](docs/architecture.md) before changing application behavior. Use the pinned Rust toolchain and the checks in [CONTRIBUTING.md](CONTRIBUTING.md).

Keep browser policy portable in `crates/browser-core` and Windows platform code in `apps/desktop`. Keep renderer content and model output outside host-command authority. Changes to browser permissions or local-model data flow should update the threat model and include a reviewable verification step.

Keep pull requests focused. Explain dependency changes and update the relevant docs when a user-visible workflow or architectural decision changes.
