---
hide:
  - navigation
  - toc
---

<!-- markdownlint-disable MD013 MD033 MD041 -->

<div class="vx-hero" markdown>

<div class="vx-hero__intro" markdown>

# Saeptum

Saeptum is a Rust library for running a job inside a sandbox with fixed bounds.
It is for Rust programs whose untrusted or heavy jobs need every limit written
down.

[Get started](getting-started.md){ .md-button .md-button--primary }
[Read the guide](capsule.md){ .md-button }

</div>

<div class="vx-hero__command" markdown>

Test the capsule crate, no KVM needed

```bash
git clone https://github.com/plurano/saeptum
cd saeptum
cargo test -p saeptum-capsule
```

</div>

</div>

Today the workspace holds two unpublished library crates,
[`saeptum-capsule`](capsule.md) and [`saeptum-microvm`](microvm.md), and an
internal test helper; no
release, published crate, WebAssembly engine, bubblewrap runner or Go binding
exists yet.

## Start here

<div class="vx-steps" markdown>

1. **[Run the first test](getting-started.md)** — clone the repository and
   run `cargo test -p saeptum-capsule` without KVM.
2. **[Inspect bounded tables](capsule.md)** — see how `MicroVmController` and
   `CapsuleRegistry` check limits and return typed refusals.
3. **[Boot on KVM](microvm.md)** — supply a Firecracker binary, kernel and
   initramfs to `RunningVm::start` for one line-framed vsock exchange.
4. **[Check planned work](roadmap.md)** — review what moved from Aegis OS and
   which runtimes, bindings and releases remain planned.

</div>

## What it does

<div class="grid cards" markdown>

- **[Bounded admission (`saeptum-capsule`)](capsule.md)** — fixed-size arrays
  and `Copy` types validate labels, memory ranges, slots and capability sets
  without starting a process or opening a socket.
- **[Firecracker microVMs (`saeptum-microvm`)](microvm.md)** — admitted rows
  boot on Linux KVM with `--no-api`, no drive, no network device and one hybrid
  vsock socket, then kill and reap on stop or drop.
- **[Explicit deadlines and lints](development.md)** — workspace rules forbid
  recursion and unchecked unwrap calls, and every framed read or process wait
  carries a count cap and a time budget.
- **[Recorded boundaries](roadmap.md)** — the codebase links no WebAssembly
  engine, uses no jailer, names the run behind each
  [measured figure](capsule.md), and marks unfinished backends as planned.

</div>

## How it works

![Flow from MicroVmRequest through saeptum-capsule admission to saeptum-microvm Firecracker execution](assets/flow.light.svg#only-light)
![Flow from MicroVmRequest through saeptum-capsule admission to saeptum-microvm Firecracker execution](assets/flow.dark.svg#only-dark)
