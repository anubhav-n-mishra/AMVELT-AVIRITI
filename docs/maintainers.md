# Maintainer guide

## GitHub

After the first successful CI run, add an active branch ruleset targeting `main`. Require pull requests, one independent approval for team changes, resolved conversations, and all three checks below. Block force pushes and deletion. Review the owner-only CODEOWNERS rule as maintainers join.

- `Rust core`
- `Windows build and tests`
- `RustSec advisory audit`

Enable private vulnerability reporting under the repository’s security settings. Give contributors the GitHub role they need and keep repository administration with maintainers. Keep these checks on all pull requests so documentation-only changes still report required status.

The initial CI can resolve dependencies without a committed lockfile. Retrieve `Cargo.lock` from the first successful Windows artifact, commit it, and remove the bootstrap fallbacks in both workflows. This gives every CI job and developer the same dependency graph.

## Windows smoke test

1. Launch on Windows x64 with the Evergreen WebView2 Runtime.
2. Navigate to a known HTTPS URL, follow a link, then use Back, Forward, and Reload.
3. Start a local development server and open its explicit HTTP address.
4. Try an unsupported URL scheme and confirm the toolbar displays validation feedback. Verify that a remote page cannot access host commands.
5. Resize the window and move it across monitors with different scaling. Verify toolbar keyboard navigation and page layout.

## Preview releases

The Windows CI artifact is a short-lived unsigned development executable. A public release requires an approved license, a committed lockfile, audited dependencies, a clean-machine smoke test, and release notes. Document signing and WebView2 prerequisites before distributing an installer. Keep release credentials out of all pull-request workflows.
