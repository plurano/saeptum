# `saeptum-microvm`

<!-- markdownlint-disable MD013 -->

`saeptum-microvm` boots a Firecracker microVM on Linux KVM for a row admitted by
[`saeptum-capsule`](capsule.md), runs newline-framed request and answer
exchanges over Firecracker's hybrid `vsock` transport, provides the guest's
bounded `AF_VSOCK` service, and tears down the process and sockets. The code
moved from Aegis OS `aegis-vesta-sandbox`
([`crates/saeptum-microvm/src/lib.rs`](../crates/saeptum-microvm/src/lib.rs)).

## What the crate gives

- **Launch from a controller row**: `RunningVm::start` and
  `RunningVm::start_with` take a `&MicroVmInstance`, write `vm-<id>/vm.json` and
  `console.log` inside `Launch.run_dir`, and spawn Firecracker with
  `--no-api --config-file`. They do not check where the row comes from or
  whether it already runs. To keep the admission limits, pass only rows that
  `saeptum_capsule::MicroVmController` admitted, and start each row once: a row
  can be copied, and the controller does not count started processes
  ([`crates/saeptum-microvm/src/vm.rs`](../crates/saeptum-microvm/src/vm.rs)).
- **Minimal machine configuration**: `config::render` emits `1` vCPU
  (`VCPU_COUNT = 1`), `smt: false`, `BOOT_ARGS`
  (`"console=ttyS0 reboot=k panic=1 pci=off"`), empty `drives`, empty
  `network-interfaces`, and one `vsock` entry bound to `v.sock` and the row's
  `VsockCid`
  ([`crates/saeptum-microvm/src/config.rs`](../crates/saeptum-microvm/src/config.rs)).
- **Bounded host-to-guest exchange**: `RunningVm::exchange` polls the host Unix
  socket until `BOOT_BUDGET` has passed, completes Firecracker's `CONNECT <port>\n` /
  `OK <port>\n` handshake, sends one single-line UTF-8 request, reads one
  bounded answer line, and turns a guest `ERROR <reason>` line into
  `MicroVmError::Refused`. `EXCHANGE_BUDGET` applies to each socket write
  and, separately, to reading the answer, so it is no limit for the exchange
  ([`crates/saeptum-microvm/src/vm.rs`](../crates/saeptum-microvm/src/vm.rs),
  [`crates/saeptum-microvm/src/line.rs`](../crates/saeptum-microvm/src/line.rs)).
- **Deterministic teardown**: `RunningVm::stop` kills the child process, reaps
  it within `STOP_BUDGET`, and removes Unix socket files from the VM directory;
  `Drop` kills and reaps the child if `stop` was not called. If `stop` runs into
  `STOP_BUDGET`, `Drop` tries once more, so the call can take two budgets
  ([`crates/saeptum-microvm/src/vm.rs`](../crates/saeptum-microvm/src/vm.rs)).
- **Guest `AF_VSOCK` responder**: `guest::serve` binds `VMADDR_CID_ANY` on the
  chosen port, answers up to `MAX_GUEST_CONNECTIONS` connections through any
  `Responder`, and stops when the count or `ACCEPT_BUDGET` expires
  ([`crates/saeptum-microvm/src/guest.rs`](../crates/saeptum-microvm/src/guest.rs)).
- **Optional boot-timer marker**: when started with
  `LaunchOptions::default().with_boot_timer(true)`, the guest can call
  `signal_boot_complete` once to write `BOOT_COMPLETE_MAGIC` (`123`) to
  Firecracker's MMIO boot-timer page via `/dev/mem` so Firecracker logs
  `Guest-boot-time`
  ([`crates/saeptum-microvm/src/guest/boot.rs`](../crates/saeptum-microvm/src/guest/boot.rs)).

## Limits and what it does not claim

[`crates/saeptum-microvm/src/lib.rs`](../crates/saeptum-microvm/src/lib.rs)
states the crate's scope boundaries:

- **Caller supplies artefacts**: the crate fetches no Firecracker binary, guest
  kernel or initramfs; the caller passes all three in `Launch`
  ([`crates/saeptum-microvm/src/vm.rs`](../crates/saeptum-microvm/src/vm.rs)).
- **No jailer**: Firecracker runs directly as the invoking user, with no chroot,
  namespace wrapper or privilege drop
  ([`crates/saeptum-microvm/src/lib.rs`](../crates/saeptum-microvm/src/lib.rs)).
- **No boot-time or memory-footprint figure**: `saeptum-microvm` reads no boot
  time itself and measures no memory footprint
  ([`crates/saeptum-microvm/src/lib.rs`](../crates/saeptum-microvm/src/lib.rs)).
- **Test scope**: passing the crate's test suite is development evidence and
  closes no hardware, isolation or release gate
  ([`crates/saeptum-microvm/src/lib.rs`](../crates/saeptum-microvm/src/lib.rs)).
- **One dated `unsafe` block**: `write_through_mapping` in
  [`crates/saeptum-microvm/src/guest/boot.rs`](../crates/saeptum-microvm/src/guest/boot.rs)
  holds the workspace's sole `unsafe` block (category D exception, entered
  `2026-10-17`, expires `2027-02-14`), checked by
  [`crates/saeptum-microvm/tests/unsafe_exception.rs`](../crates/saeptum-microvm/tests/unsafe_exception.rs).

## Fixed bounds and budgets

Every loop has a scalar count bound, and every framed read, socket write and
process wait also has a time budget
([`crates/saeptum-microvm/src/vm.rs`](../crates/saeptum-microvm/src/vm.rs),
[`crates/saeptum-microvm/src/line.rs`](../crates/saeptum-microvm/src/line.rs),
[`crates/saeptum-microvm/src/guest.rs`](../crates/saeptum-microvm/src/guest.rs)):

| Constant | Value | Meaning | Source |
| :--- | :--- | :--- | :--- |
| `VCPU_COUNT` | `1` | vCPUs configured per microVM (`smt: false`) | [`config.rs`](../crates/saeptum-microvm/src/config.rs) |
| `MAX_SOCKET_PATH_BYTES` | `107` bytes | Longest `AF_UNIX` path accepted for `v.sock` | [`config.rs`](../crates/saeptum-microvm/src/config.rs) |
| `BOOT_BUDGET` | `10` s | Time from process spawn in which a connection attempt may start; the check runs before each attempt, so an attempt can end later, and every later `exchange` is refused | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs) |
| `HANDSHAKE_BUDGET` | `1` s | Read and write budget for one `CONNECT` / `OK` handshake | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs) |
| `EXCHANGE_BUDGET` | `5` s | Host budget for each socket write and, separately, for reading the answer; the check runs before each read, so a last read can end up to one more budget later | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs) |
| `STOP_BUDGET` | `5` s | Budget for one attempt to reap a killed Firecracker process | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs) |
| `POLL` / `MAX_POLLS` | `10` ms / `1000` | Poll interval and scalar poll cap on host waits | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs) |
| `MAX_DIRECTORY_ENTRIES` | `64` | Directory entries swept when removing sockets on stop | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs) |
| `MAX_ACK_BYTES` | `32` bytes | Byte cap on Firecracker's `OK <port>\n` handshake line | [`line.rs`](../crates/saeptum-microvm/src/line.rs) |
| `MAX_GUEST_CONNECTIONS` | `16` | Maximum connections one `guest::serve` call answers | [`guest.rs`](../crates/saeptum-microvm/src/guest.rs) |
| `ACCEPT_BUDGET` | `120` s | Guest listener wait for the next connection before returning | [`guest.rs`](../crates/saeptum-microvm/src/guest.rs) |
| `GUEST_EXCHANGE_BUDGET` | `5` s | Per-connection read and write timeout inside the guest | [`guest.rs`](../crates/saeptum-microvm/src/guest.rs) |
| `BACKLOG` | `4` | Listen backlog on the guest `AF_VSOCK` socket | [`guest.rs`](../crates/saeptum-microvm/src/guest.rs) |
| `BOOT_TIMER_ADDRESS` | `Some(0xc000_0000)` (`x86_64`), `Some(0x4000_0000)` (`aarch64`), `None` (other) | Guest-physical MMIO address of Firecracker's boot timer | [`guest/boot.rs`](../crates/saeptum-microvm/src/guest/boot.rs) |

## Main types and functions

Public items are re-exported at the crate root
([`crates/saeptum-microvm/src/lib.rs`](../crates/saeptum-microvm/src/lib.rs)).

| Item | Role | Source |
| :--- | :--- | :--- |
| `Launch<'a>`, `LaunchOptions` | Host paths (`firecracker`, `kernel`, `initrd`, `run_dir`) and `--boot-timer` switch | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs) |
| `RunningVm`, `Stopped` | Live Firecracker process handle (`start`, `start_with`, `exchange`, `alive`, `stop`) and exit summary | [`vm.rs`](../crates/saeptum-microvm/src/vm.rs) |
| `VmConfig<'a>`, `check_socket_path`, `render` | Per-VM JSON configuration builder and `AF_UNIX` path validator | [`config.rs`](../crates/saeptum-microvm/src/config.rs) |
| `Responder`, `Service`, `serve`, `answer` | Guest-side `AF_VSOCK` request trait, port/byte config, bounded listener and line framer | [`guest.rs`](../crates/saeptum-microvm/src/guest.rs) |
| `signal_boot_complete` | Writes `BOOT_COMPLETE_MAGIC` (`123`) to `BOOT_TIMER_ADDRESS` through `/dev/mem` | [`guest/boot.rs`](../crates/saeptum-microvm/src/guest/boot.rs) |
| `read_line`, `connect_command`, `parse_ack`, `Unframed` | Byte-bounded, deadline-checked line reader and hybrid-vsock handshake helpers | [`line.rs`](../crates/saeptum-microvm/src/line.rs) |
| `MicroVmError`, `timed_out`, `deadline_error` | Failure enum (`Capsule`, `Io`, `Deadline`, `Protocol`, `Refused`) and timeout helpers | [`error.rs`](../crates/saeptum-microvm/src/error.rs), [`line.rs`](../crates/saeptum-microvm/src/line.rs) |
