# Contributing

Thanks for your interest in contributing. This project is part of an active development portfolio; APIs and behavior may change between releases. Issues and PRs are welcome.

## Development setup

- Rust stable. The workspace pulls in the Solana 2.x client crates, so a cold build takes a while and the debug `target/` directory gets large; `CARGO_PROFILE_DEV_DEBUG=0` keeps it smaller.
- `cargo check --workspace --all-targets` and `cargo test --workspace` are what CI runs. Tests need no network and no Solana validator.
- `programs/strm-token` (the Anchor program) is not part of the Cargo workspace and is not built in CI yet.
- See `AGENTS.md` for the layout and the list of things not to touch.

## Reporting issues

When opening an issue, please include:

- The version (or commit) you're on
- Your platform / language runtime version
- A minimal reproduction
- What you expected vs. what happened

If you have a fix or workaround, mention it — even partial information helps.

## Pull requests

1. **Fork** the repository and create a feature branch from `main`.
2. **Make focused changes**: keep each PR scoped to one logical change.
3. **Add tests** for new behavior or bug fixes when there's a reasonable place to put them.
4. **Run existing tests** locally and ensure they pass.
5. **Write a clear commit message** that explains *why* the change is needed, not just *what* changed.
6. **Open a PR** with a description that covers motivation, approach, and any tradeoffs.

Smaller, well-described PRs are merged faster than large multi-purpose ones.

## Code style

- Match the existing style in the file you're editing.
- If the repo has a formatter or linter configured (`rustfmt`, `black`, `prettier`, etc.), run it before pushing.
- Add type annotations where the language supports them.
- Avoid drive-by reformatting unrelated code in the same PR.

## Tests

- Add tests for new behavior when there's a reasonable place to put them.
- Update tests that the change breaks rather than deleting them; if behavior is genuinely deprecated, document why in the PR.

## Documentation

- Update the README or docs site (`documentation/`) when public behavior changes.
- New features that are reachable from the public API need at least a one-paragraph note.

## Areas that need help

- Documentation polish and missing examples
- Test coverage on edge cases
- Platform-specific bug reports
- Real-world usage notes

## Code of conduct

This project follows the [Cryptuon code of conduct](https://github.com/cryptuon/.github/blob/main/CODE_OF_CONDUCT.md).

## Releasing

Maintainers only. Move the `[Unreleased]` entries in `CHANGELOG.md` under a new `## [X.Y.Z] - YYYY-MM-DD` heading, bump the crate versions if needed, and merge that to `main`.
Then tag the merge commit `vX.Y.Z` and push the tag (`git tag vX.Y.Z && git push origin vX.Y.Z`).
The release workflow creates the GitHub Release with that `CHANGELOG.md` section as its notes, and fails if the section is missing.

## Questions

Ask in [Discussions Q&A](https://github.com/cryptuon/streamsync/discussions/categories/q-a) if you're unsure about:

- Whether a contribution is in scope
- How to set up the development environment
- Architecture or design decisions
- Whether a feature is planned

Reaching the maintainer privately: **contact@cryptuon.com**. Security findings go in public
issues with the `security` label (they are public on purpose while the project is pre-launch);
see [SECURITY.md](SECURITY.md) for the private option.

## Pick an issue

- All open work is on the Cryptuon roadmap board: https://github.com/orgs/cryptuon/projects/1
- Labels: [`good first issue`](https://github.com/cryptuon/streamsync/labels/good%20first%20issue) for small,
  self-contained items; [`help wanted`](https://github.com/cryptuon/streamsync/labels/help%20wanted) for work
  the maintainers would welcome; [`agent-ready`](https://github.com/cryptuon/streamsync/labels/agent-ready)
  for issues that name the files involved and have "Done when" criteria, suitable for a coding agent.
- Comment on the issue to claim it before you start, so two people don't do the same work.
- Keep a PR to one issue and link it with `Fixes #N`.
- `AGENTS.md` lists the exact build, test and lint commands and the project layout.
- The org-wide guide: https://github.com/cryptuon/.github/blob/main/CONTRIBUTING.md
