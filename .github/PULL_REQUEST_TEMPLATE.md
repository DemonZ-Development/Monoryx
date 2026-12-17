## Summary

Describe what changed and why.

## Related Issue

Fixes # or relates to #

## Type of Change

- [ ] Bug fix (non-breaking change that fixes an issue)
- [ ] New feature (non-breaking change that adds functionality)
- [ ] Performance or memory improvement
- [ ] Accessibility or UX improvement
- [ ] Documentation or packaging update
- [ ] Refactoring (no functional changes)

## Verification

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --locked --all-targets --all-features -- -D warnings` passes
- [ ] `cargo test --locked --all-targets --all-features` passes
- [ ] Tested on target OS (Windows / Linux / macOS):

## Checklist

- [ ] Code follows `CONTRIBUTING.md` style rules and uses `Result`-based error handling
- [ ] Added unit tests for deterministic logic where applicable
- [ ] No secrets, tokens, game JARs, or user files are included
- [ ] Documentation updates included if behavior or flags changed
