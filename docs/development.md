# Development

<!-- markdownlint-disable MD013 -->

This page covers the workspace layout, coding rules, local verification targets
and Continuous Integration (CI) checks of Saeptum. Read
[`CONTRIBUTING.md`](../CONTRIBUTING.md) alongside [`AGENTS.md`](../AGENTS.md)
before opening a pull request.

## Workspace layout and toolchain

The root [`Cargo.toml`](../Cargo.toml) lists every member explicitly rather than
globbing `crates/*`, enforced by
[`crates/saeptum-capsule/tests/manifest_hygiene.rs`](../crates/saeptum-capsule/tests/manifest_hygiene.rs):

- [`crates/saeptum-capsule`](../crates/saeptum-capsule/Cargo.toml): bounded
  admission tables and types (`[lints] workspace = true`).
- [`crates/saeptum-microvm`](../crates/saeptum-microvm/Cargo.toml): Firecracker
  KVM runner and guest `AF_VSOCK` service (restates workspace lints with
  `unsafe_code = "deny"` for one dated exception, verified by
  [`crates/saeptum-microvm/tests/unsafe_exception.rs`](../crates/saeptum-microvm/tests/unsafe_exception.rs)).
- [`crates/test-support`](../crates/test-support/Cargo.toml): internal workspace
  file-reading and bounded source-walk helpers (`public-api = false`, excluded
  from `cargo-semver-checks` by [`tools/semver_scope.py`](../tools/semver_scope.py)).

[`Cargo.toml`](../Cargo.toml) declares Rust `1.101.0` and edition `2024`, and
[`rust-toolchain.toml`](../rust-toolchain.toml) pins the same channel.
Formatting follows [`rustfmt.toml`](../rustfmt.toml) (`max_width = 100`,
Unix newlines).

## Standards and lints

The repository adopts the High-Integrity Systems Standard (HISS) and modernized
NASA JPL Power-of-10 rules declared in [`CONTRIBUTING.md`](../CONTRIBUTING.md)
and [`AGENTS.md`](../AGENTS.md):

- **Control flow and complexity**: no recursion (HISS-01), scalar bounds on
  every loop and explicit deadlines on every I/O wait (HISS-02), function length
  at most `60` lines and cognitive complexity at most `15` in
  [`clippy.toml`](../clippy.toml), and McCabe cyclomatic complexity at most `10`
  checked by [`tools/complexity/run.py`](../tools/complexity/run.py).
- **Deadline-safe listeners**: [`clippy.toml`](../clippy.toml) disallows
  `std::os::unix::net::UnixListener` because its `accept` takes no timeout,
  requiring `socket2::Socket` with `set_read_timeout`.
- **Checked arithmetic and errors**: workspace Clippy lints in
  [`Cargo.toml`](../Cargo.toml) deny `unwrap_used`, `expect_used`,
  `unwrap_in_result`, `panic`, `indexing_slicing`, `arithmetic_side_effects`,
  `todo`, `unimplemented`, `unreachable`, `dbg_macro`, `print_stdout`,
  `print_stderr` and `exit`, plus `missing_docs = "deny"`.
- **3D testing and commits**: every public interface carries positive, negative
  and boundary tests (HISS-15), and commit messages follow Conventional Commits
  with `!` and a `Migration:` footer on breaking API changes
  ([`CONTRIBUTING.md`](../CONTRIBUTING.md)).

## Verification gates

[`AGENTS.md`](../AGENTS.md) and [`CONTRIBUTING.md`](../CONTRIBUTING.md) name the
local repository gate defined in [`Makefile`](../Makefile):

```bash
make verify-all
```

`make verify-all` runs agent-context verification, HISS audit against
[`.standards-baseline.json`](../.standards-baseline.json), REUSE licence
checks ([`tools/check_reuse.py`](../tools/check_reuse.py)), `cargo-deny` licence
and advisory checks ([`deny.toml`](../deny.toml)) with planted negative crates
under `tools/deny/fixtures/`, mutant-exclusion expiry checks
([`.cargo/mutants.toml`](../.cargo/mutants.toml),
[`tools/check_mutant_exclusions.py`](../tools/check_mutant_exclusions.py)),
Bandit `nosec` checks ([`tools/check_nosec.py`](../tools/check_nosec.py)),
ruleset required-check alignment
([`tools/check_required_checks.py`](../tools/check_required_checks.py)),
the location of planted crates
([`tools/check_planted_crates.py`](../tools/check_planted_crates.py)), the
release download selftest ([`tools/fetch_release.py`](../tools/fetch_release.py)),
the wording check of the agent files, public-API semver checks
([`tools/semver_scope.py`](../tools/semver_scope.py)) and cyclomatic complexity ([`tools/complexity/run.py`](../tools/complexity/run.py)).

Four workflows run under `.github/workflows/`. The first two run on pull
requests, on pushes to `main` and in the merge queue (`merge_group`):

- [`.github/workflows/ci.yml`](../.github/workflows/ci.yml): `cargo fmt`,
  `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --all-features` with `RUSTFLAGS="-D warnings"`, `make licences`,
  `make advisories`, `make complexity` and the `nosec`, required-check,
  planted-crate and release-download checks. On pull requests only, also
  `cargo-mutants` on changed code and `cargo-semver-checks` for
  `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`.
- [`.github/workflows/reuse.yml`](../.github/workflows/reuse.yml): REUSE
  licensing compliance against [`REUSE.toml`](../REUSE.toml) and `LICENSES/`.

The other two build and publish this site:

- [`.github/workflows/docs.yml`](../.github/workflows/docs.yml): on pull
  requests and in the merge queue, unit tests for
  [`tools/docs/repo_links.py`](../tools/docs/repo_links.py) and
  `mkdocs build --strict`.
- [`.github/workflows/pages.yml`](../.github/workflows/pages.yml): runs that
  build on pushes to `main` and publishes `site/` to GitHub Pages.

## Documentation site build

The site builds from `docs/` with [`mkdocs.yml`](../mkdocs.yml) and the
hash-pinned packages in `docs/requirements.txt` (`mkdocs==1.6.1` and
`mkdocs-material==9.8.3` from `docs/requirements.in`). Fonts live in
`docs/assets/fonts/` and styling in `docs/stylesheets/site.css`, so pages load
no external scripts, fonts or images. Relative links from `docs/` to repository
source files are rewritten to forge links at build time by
[`tools/docs/repo_links.py`](../tools/docs/repo_links.py).
