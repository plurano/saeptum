# `saeptum-capsule`

<!-- markdownlint-disable MD013 -->

`saeptum-capsule` holds the bounded admission tables, validated identifier and
memory types, capability wire encoding, monitor identities and provenance
wrappers of Saeptum. The code moved from Aegis OS `aegis-vesta`
([`crates/saeptum-capsule/src/lib.rs`](../crates/saeptum-capsule/src/lib.rs)).

## What the crate gives

- **Fixed-size microVM admission**: `MicroVmController` stores up to
  `MAX_MICROVMS` (`64`) rows in an inline array, assigns `VmId` values starting
  at `FIRST_VM_ID` (`100`), derives each guest `VsockCid` above the reserved
  identifiers (`FIRST_GUEST_CID = 3`), and returns `false` when `terminate` is
  given an unknown `VmId`
  ([`crates/saeptum-capsule/src/microvm.rs`](../crates/saeptum-capsule/src/microvm.rs)).
- **Fixed-size capsule registry**: `CapsuleRegistry` stores up to
  `MAX_WASM_CAPSULES` (`128`) rows in an inline array, assigns 1-based
  `CapsuleSlot` numbers, tracks `CapabilitySet` grants, and reports total
  admitted memory with saturating addition via `permitted_memory_bytes`
  ([`crates/saeptum-capsule/src/capsule.rs`](../crates/saeptum-capsule/src/capsule.rs)).
- **Inline validated identifiers**: `Label` (up to `32` bytes) and
  `CorrelationId` (up to `64` bytes) validate non-empty ASCII characters
  (`a-z`, `A-Z`, `0-9`, `.`, `-`, `_`, `:`, `@`, `/`) into `ArrayString`
  storage without heap allocation or silent truncation
  ([`crates/saeptum-capsule/src/id.rs`](../crates/saeptum-capsule/src/id.rs)).
- **Bounded wire decoding**: `CapabilitySet` serialises as tag strings
  (`network`, `filesystem-read`, `filesystem-write`, `zenoh-ipc`) and refuses
  unknown tags or lists longer than `MAX_CAPABILITY_ENTRIES` (`4`)
  ([`crates/saeptum-capsule/src/encoding.rs`](../crates/saeptum-capsule/src/encoding.rs)).
- **Monitor-tagged figures**: `Measured<T>` pairs a number with the
  `VmmIdentity` and run string that produced it, while `Unmeasured<T>` marks
  recorded targets that are not observations
  ([`crates/saeptum-capsule/src/measured.rs`](../crates/saeptum-capsule/src/measured.rs),
  [`crates/saeptum-capsule/src/unmeasured.rs`](../crates/saeptum-capsule/src/unmeasured.rs)).
- **Queue-depth accounting**: `RingCore` rejects submission batches past
  `IOURING_QUEUE_DEPTH` (`1024`)
  ([`crates/saeptum-capsule/src/ring.rs`](../crates/saeptum-capsule/src/ring.rs)).

## What it does not do

`saeptum-capsule` starts nothing and isolates nothing
([`crates/saeptum-capsule/src/lib.rs`](../crates/saeptum-capsule/src/lib.rs)):

- No `KVM` ioctl, no Firecracker or `QEMU` process, no jailer, no monitor
  socket and no guest kernel
  ([`crates/saeptum-capsule/src/microvm.rs`](../crates/saeptum-capsule/src/microvm.rs)).
- No WebAssembly engine: nothing compiles, instantiates or executes a module,
  and `CapabilitySet` is a bitset with no runtime behind it
  ([`crates/saeptum-capsule/src/capsule.rs`](../crates/saeptum-capsule/src/capsule.rs)).
- No `io_uring` syscall or ring mapping in `RingCore`
  ([`crates/saeptum-capsule/src/ring.rs`](../crates/saeptum-capsule/src/ring.rs)).
- `VMM_PROBES` records two hand-run `--version` outputs from one host on
  `2026-09-13`; no code in the crate runs those commands
  ([`crates/saeptum-capsule/src/vmm.rs`](../crates/saeptum-capsule/src/vmm.rs)).

Two integration tests guard those boundaries:
[`crates/saeptum-capsule/tests/stubbed_effects.rs`](../crates/saeptum-capsule/tests/stubbed_effects.rs)
sweeps library sources against 22 process, I/O and engine identifiers, and
[`crates/saeptum-capsule/tests/manifest_hygiene.rs`](../crates/saeptum-capsule/tests/manifest_hygiene.rs)
forbids engine, monitor, `libc` and async runtime dependencies in
[`crates/saeptum-capsule/Cargo.toml`](../crates/saeptum-capsule/Cargo.toml).

## Fixed bounds and constants

| Constant | Value | Meaning | Source |
| :--- | :--- | :--- | :--- |
| `MAX_MICROVMS` | `64` | Maximum rows in `MicroVmController` | [`microvm.rs`](../crates/saeptum-capsule/src/microvm.rs) |
| `FIRST_VM_ID` | `100` | First `VmId` handed out by `MicroVmController::spawn` | [`microvm.rs`](../crates/saeptum-capsule/src/microvm.rs) |
| `FIRST_GUEST_CID` | `3` | Lowest admissible guest `VsockCid` (`0..=2` reserved) | [`microvm.rs`](../crates/saeptum-capsule/src/microvm.rs) |
| `MIN_GUEST_MEMORY_MIB` ..= `MAX_GUEST_MEMORY_MIB` | `1..=1024` MiB | Admissible range for `GuestMemoryMib` | [`microvm.rs`](../crates/saeptum-capsule/src/microvm.rs) |
| `MAX_WASM_CAPSULES` | `128` | Maximum rows in `CapsuleRegistry` and upper bound of `CapsuleSlot` | [`capsule.rs`](../crates/saeptum-capsule/src/capsule.rs) |
| `MIN_CAPSULE_MEMORY_BYTES` ..= `MAX_CAPSULE_MEMORY_BYTES` | `64` KiB ..= `64` MiB | Admissible range for `CapsuleMemoryLimit` (`65_536..=67_108_864` bytes) | [`capsule.rs`](../crates/saeptum-capsule/src/capsule.rs) |
| `MAX_CAPABILITY_ENTRIES` | `4` | Maximum capability strings read from a wire sequence | [`encoding.rs`](../crates/saeptum-capsule/src/encoding.rs) |
| `MAX_LABEL_LEN` | `32` bytes | Maximum length of a `Label` | [`id.rs`](../crates/saeptum-capsule/src/id.rs) |
| `MAX_CORRELATION_LEN` | `64` bytes | Maximum length of a `CorrelationId` | [`id.rs`](../crates/saeptum-capsule/src/id.rs) |
| `IOURING_QUEUE_DEPTH` | `1024` | Maximum entries accepted in one `RingCore::submit` call | [`ring.rs`](../crates/saeptum-capsule/src/ring.rs) |

`MEASURED_BOOT_TIME_MS` (`306` ms) and `MEASURED_FOOTPRINT_KIB` (`61_620` KiB)
record median figures from Aegis OS run `r20261017T124857-0027` on Firecracker
`1.17.0`; both miss the unmeasured targets `BOOT_TIME_TARGET_MS` (`125` ms) and
`FOOTPRINT_TARGET_MIB` (`5` MiB), and `QemuMicrovm` rows carry `None` rather
than borrowing Firecracker's number
([`crates/saeptum-capsule/src/microvm.rs`](../crates/saeptum-capsule/src/microvm.rs),
[`crates/saeptum-capsule/tests/measured_figures.rs`](../crates/saeptum-capsule/tests/measured_figures.rs)).

## Main types

Every public item is re-exported at the crate root
([`crates/saeptum-capsule/src/lib.rs`](../crates/saeptum-capsule/src/lib.rs)),
and every decision-path value is `Copy`
([`crates/saeptum-capsule/tests/allocation_bounds.rs`](../crates/saeptum-capsule/tests/allocation_bounds.rs)).

| Type | Role | Source |
| :--- | :--- | :--- |
| `MicroVmController` | Fixed 64-row sandbox table (`spawn`, `terminate`, `get`, `count`, `running`) | [`microvm.rs`](../crates/saeptum-capsule/src/microvm.rs) |
| `MicroVmRequest` | Validated request; refuses `accelerator = true` when `vmm` lacks PCI passthrough | [`microvm.rs`](../crates/saeptum-capsule/src/microvm.rs) |
| `MicroVmInstance` | Admitted sandbox row carrying `VmId`, `GuestMemoryMib`, `VsockCid` and `VmState` | [`microvm.rs`](../crates/saeptum-capsule/src/microvm.rs) |
| `GuestMemoryMib`, `VsockCid`, `VmId`, `VmState` | Validated microVM parameters, identifier and lifecycle enum | [`microvm.rs`](../crates/saeptum-capsule/src/microvm.rs) |
| `CapsuleRegistry`, `WasmCapsule` | Fixed 128-row capsule table (`register`, `get`, `permitted_memory_bytes`) and row record | [`capsule.rs`](../crates/saeptum-capsule/src/capsule.rs) |
| `CapsuleSlot`, `CapsuleMemoryLimit` | Validated 1-based slot (`1..=128`) and byte limit (`64` KiB ..= `64` MiB) | [`capsule.rs`](../crates/saeptum-capsule/src/capsule.rs) |
| `Capability`, `CapabilitySet` | Four-variant capability enum and bitset with bounded `serde` tag-list encoding | [`capsule.rs`](../crates/saeptum-capsule/src/capsule.rs), [`encoding.rs`](../crates/saeptum-capsule/src/encoding.rs) |
| `Label`, `CorrelationId`, `IdError` | Inline ASCII identifiers and their validation failure enum | [`id.rs`](../crates/saeptum-capsule/src/id.rs) |
| `VmmIdentity`, `VmmProbe` | Monitor choice (`Firecracker`, `QemuMicrovm`), PCI capability rule and probe record | [`vmm.rs`](../crates/saeptum-capsule/src/vmm.rs) |
| `Measured<T>`, `Unmeasured<T>` | Provenance wrapper requiring a `VmmIdentity` and run id, and target wrapper | [`measured.rs`](../crates/saeptum-capsule/src/measured.rs), [`unmeasured.rs`](../crates/saeptum-capsule/src/unmeasured.rs) |
| `RingCore` | Per-core submission batch bound and counters | [`ring.rs`](../crates/saeptum-capsule/src/ring.rs) |
| `SandboxError` | Typed refusal enum naming the bound each rejected input hit | [`error.rs`](../crates/saeptum-capsule/src/error.rs) |
