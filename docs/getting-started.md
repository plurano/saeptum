# Getting started

<!-- markdownlint-disable MD013 -->

Saeptum is a Rust workspace with two library crates:
[`saeptum-capsule`](capsule.md) and [`saeptum-microvm`](microvm.md). Neither
crate is published on crates.io (`publish = false` in
[`crates/saeptum-capsule/Cargo.toml`](../crates/saeptum-capsule/Cargo.toml) and
[`crates/saeptum-microvm/Cargo.toml`](../crates/saeptum-microvm/Cargo.toml)),
and there is no release yet, so you build from a Git checkout.

## Toolchain

The workspace declares Rust `1.101.0` and edition `2024` in
[`Cargo.toml`](../Cargo.toml) and pins the same channel with `rustfmt` and
`clippy` in [`rust-toolchain.toml`](../rust-toolchain.toml).

## Test `saeptum-capsule`

`saeptum-capsule` holds the bounded admission tables and validated types. It
opens no `/dev/kvm` device, starts no process and creates no socket
([`crates/saeptum-capsule/src/lib.rs`](../crates/saeptum-capsule/src/lib.rs)).
Clone the repository and run its test suite on any host with the pinned Rust
toolchain:

```bash
git clone https://github.com/plurano/saeptum && cd saeptum \
  && cargo test -p saeptum-capsule
```

Every test binary and the doctest suite end with `test result: ok.`. That run
covers table bounds, typed refusals, wire encoding, checks that the
types on decision paths are `Copy` and keep a fixed size
([`crates/saeptum-capsule/tests/allocation_bounds.rs`](../crates/saeptum-capsule/tests/allocation_bounds.rs)),
and the source sweep that refuses process, filesystem and socket identifiers
([`crates/saeptum-capsule/tests/stubbed_effects.rs`](../crates/saeptum-capsule/tests/stubbed_effects.rs)).

## What `saeptum-microvm` needs on the host

`saeptum-microvm` boots a Firecracker process for a row admitted by
`MicroVmController`
([`crates/saeptum-microvm/src/lib.rs`](../crates/saeptum-microvm/src/lib.rs)).
It fetches no artefacts and sets up no host privileges on its own.

### Host operating system and devices

- **Linux**: `saeptum-microvm` uses `AF_VSOCK` through `socket2`, which builds
  on Linux ([`.github/workflows/ci.yml`](../.github/workflows/ci.yml),
  [`crates/saeptum-microvm/src/guest.rs`](../crates/saeptum-microvm/src/guest.rs)).
- **KVM access**: running a real Firecracker microVM requires read and write
  access to `/dev/kvm` on an `x86_64` or `aarch64` host
  ([Firecracker's own guide](https://github.com/firecracker-microvm/firecracker/blob/main/docs/getting-started.md)).
  The crate's own test suite uses Unix-domain socket fixtures and stub scripts,
  so `cargo test -p saeptum-microvm` runs on Linux without booting a guest
  ([`crates/saeptum-microvm/tests/running_vm.rs`](../crates/saeptum-microvm/tests/running_vm.rs)).

### Caller-supplied `Launch` paths

[`Launch`](../crates/saeptum-microvm/src/vm.rs) takes four filesystem paths
from the caller. The kernel, initramfs and socket paths must be UTF-8:

| Field | What the caller supplies | Source |
| :--- | :--- | :--- |
| `firecracker` | Executable Firecracker binary (`VmmIdentity::Firecracker` pins `1.17.0` in `saeptum-capsule`) | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs), [`vmm.rs`](../crates/saeptum-capsule/src/vmm.rs) |
| `kernel` | Uncompressed guest Linux kernel image | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs), [`config.rs`](../crates/saeptum-microvm/src/config.rs) |
| `initrd` | Initramfs image whose init runs the bounded `AF_VSOCK` guest service (`serve`) | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs), [`guest.rs`](../crates/saeptum-microvm/src/guest.rs) |
| `run_dir` | Writable directory where each VM creates `vm-<id>/vm.json`, `console.log` and `v.sock` | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs) |

Give all four as absolute paths. Firecracker starts inside `<run_dir>/vm-<id>`,
so it would look for a relative configuration, kernel or initramfs path there
and not in your own working directory
([`spawn`](../crates/saeptum-microvm/src/vm.rs)).

`run_dir` must exist before the first launch. A VM folder stays after its VM has
stopped, and a launch refuses a `vm-<id>` folder that is already there. The
numbers start at 100 again with each new controller, so use an empty `run_dir`
or remove the old folders before a new run.

Keep `run_dir` short: `AF_UNIX` limits `<run_dir>/vm-<id>/v.sock` to at most
`107` bytes with no ASCII whitespace or control characters, and
[`check_socket_path`](../crates/saeptum-microvm/src/config.rs) refuses longer
paths before creating the directory.

### What is absent by design

- **No jailer**: Firecracker starts directly as the invoking user
  ([`crates/saeptum-microvm/src/lib.rs`](../crates/saeptum-microvm/src/lib.rs)).
- **No network or block setup**: the rendered configuration passes empty arrays
  for `drives` and `network-interfaces`, so no tap interface, bridge or root
  disk image is needed
  ([`crates/saeptum-microvm/src/config.rs`](../crates/saeptum-microvm/src/config.rs)).
- **No API socket**: Firecracker boots with `--no-api --config-file`, so
  nothing reconfigures the VM after launch
  ([`crates/saeptum-microvm/src/config.rs`](../crates/saeptum-microvm/src/config.rs),
  [`crates/saeptum-microvm/src/vm.rs`](../crates/saeptum-microvm/src/vm.rs)).
