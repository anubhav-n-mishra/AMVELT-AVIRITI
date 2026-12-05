# Contributing

Set up the Windows toolchain described in the [README](README.md). Linux is suitable for browser-core development. Windows is required to run and validate the desktop preview.

## Checks

```powershell
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release -p aviriti
```

For the first build, generate `Cargo.lock` with `cargo generate-lockfile` if it is absent. Commit the lockfile for subsequent builds. On Linux, use `cargo test --locked -p aviriti-browser-core`.

Before changing desktop behavior, check the [Windows smoke test](docs/maintainers.md#windows-smoke-test). Record results in your pull request. Add focused regression coverage when changing navigation policy or any other behavior with a defined failure case.

## Working in parallel

Open an issue for multi-file changes that touch the same interface as another contributor. Assign one owner per issue. Use small branches and open a draft pull request as soon as the interface and verification plan are visible.

| Work area | Starting point |
| --- | --- |
| Window, toolbar, and page lifecycle | `apps/desktop` |
| Navigation and shared policy | `crates/browser-core` |
| Model integration and proposed actions | Product milestones and threat model |
| CI, packaging, and release notes | `.github/workflows` and maintainer guide |

Reviewers should reproduce user-visible fixes where practical and check data and permission changes against the threat model.
