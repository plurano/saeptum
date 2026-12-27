# Roadmap and status

<!-- markdownlint-disable MD013 -->

Saeptum was started to bring two existing sandbox implementations, from Aegis OS
and Epitrop, and a planned cluster one under one Rust library interface. Each
upstream repository keeps its own copy only until a Saeptum release covers it,
and then depends on the release instead.

## What exists in the tree today

The repository is public and holds a three-crate Cargo workspace
([`Cargo.toml`](../Cargo.toml)):

- **[`saeptum-capsule`](capsule.md)** (moved from Aegis OS `aegis-vesta`,
  [`crates/saeptum-capsule/src/lib.rs`](../crates/saeptum-capsule/src/lib.rs)):
  bounded `MicroVmController` (64 rows) and `CapsuleRegistry` (128 rows),
  validated identifiers and memory limits, `CapabilitySet` wire encoding,
  `VmmIdentity`, `Measured<T>` and `Unmeasured<T>` wrappers, and `RingCore`
  batch-depth accounting. Starts nothing and isolates nothing.
- **[`saeptum-microvm`](microvm.md)** (moved from Aegis OS
  `aegis-vesta-sandbox`,
  [`crates/saeptum-microvm/src/lib.rs`](../crates/saeptum-microvm/src/lib.rs)):
  boots an admitted row in Firecracker on Linux KVM with `--no-api`, no drive,
  no network interface and one hybrid `vsock` device, runs bounded single-line
  request/answer exchanges against `guest::serve`, and kills and reaps the
  process on stop or drop. Uses no jailer and states no boot-time or
  memory-footprint figure.
- **`test-support`**
  ([`crates/test-support/src/lib.rs`](../crates/test-support/src/lib.rs)):
  internal test-only workspace helpers (`public-api = false`).

## What is planned and does not exist today

None of the items below is implemented in this repository today:

| Planned item | Current state in the repository |
| :--- | :--- |
| **WebAssembly capsule engine** (planned) | `CapsuleRegistry` stores slots, memory limits and `CapabilitySet` values only; no WebAssembly runtime is linked or executed ([`crates/saeptum-capsule/src/capsule.rs`](../crates/saeptum-capsule/src/capsule.rs), [`crates/saeptum-capsule/tests/manifest_hygiene.rs`](../crates/saeptum-capsule/tests/manifest_hygiene.rs)). |
| **Linux `bubblewrap` and `systemd-run` runner** (planned) | Planned consolidation of Epitrop's sandboxed job runner (`internal/supervisor/sandbox_linux.go`); no `bubblewrap` or `systemd-run` runner exists here today. |
| **Kubernetes cluster agent sandbox** (planned) | Planned third sandbox backend; no cluster or container sandbox code exists here today. |
| **Go binding** (planned) | Planned binding for Go callers; no C ABI crate, `bindgen`/`cc` build script or Go module exists in the tree today ([`crates/saeptum-capsule/tests/manifest_hygiene.rs`](../crates/saeptum-capsule/tests/manifest_hygiene.rs)). |
| **First release and published crates** (planned) | No Git release tag exists yet, both library manifests set `publish = false` ([`crates/saeptum-capsule/Cargo.toml`](../crates/saeptum-capsule/Cargo.toml), [`crates/saeptum-microvm/Cargo.toml`](../crates/saeptum-microvm/Cargo.toml)), and [`.standards.yaml`](../.standards.yaml) records the open release-workflow supply-chain exception. |

## Recorded maintenance deadlines

Dated exceptions in the repository carry explicit expiry dates:

- `write_through_mapping` in
  [`crates/saeptum-microvm/src/guest/boot.rs`](../crates/saeptum-microvm/src/guest/boot.rs)
  (the workspace's one `unsafe` block, for mapping Firecracker's boot-timer
  page) expires on `2027-02-14` and is enforced by
  [`crates/saeptum-microvm/tests/unsafe_exception.rs`](../crates/saeptum-microvm/tests/unsafe_exception.rs).
- The mutant exclusions in [`.cargo/mutants.toml`](../.cargo/mutants.toml) carry
  expiry dates, checked by
  [`tools/check_mutant_exclusions.py`](../tools/check_mutant_exclusions.py).
- The exceptions in [`.standards.yaml`](../.standards.yaml) carry an `expires`
  date each, in January and February 2027. `make audit` warns before a date is
  reached and fails once an entry has expired.
