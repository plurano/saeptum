<!--
SPDX-FileCopyrightText: 2026 Lusoris <lusoris@pm.me>
SPDX-License-Identifier: EUPL-1.2
-->

<!-- markdownlint-disable MD013 MD023 MD033 MD036 MD041 -->
<div align="center">
  <p>
    <picture>
    <source media="(max-width: 600px)" srcset="docs/assets/readme-phone.png">
    <img src="docs/assets/readme.png" width="100%" alt="Saeptum, a glass dome enclosing a workshop">
  </picture>
  </p>
</div>

# Saeptum

Saeptum is a Rust library that checks sandbox limits and launches Firecracker microVMs.

[![Release: none yet](https://img.shields.io/badge/release-none_yet-94a3b8?style=for-the-badge&labelColor=111a35)](https://plurano.github.io/saeptum/roadmap/)
[![CI](https://img.shields.io/github/actions/workflow/status/plurano/saeptum/ci.yml?branch=main&label=CI&style=for-the-badge&labelColor=111a35)](https://github.com/plurano/saeptum/actions/workflows/ci.yml)
[![Licence: EUPL-1.2](https://img.shields.io/badge/licence-EUPL--1.2-3b82f6?style=for-the-badge&labelColor=111a35)](LICENSES/EUPL-1.2.txt)

## First check without KVM

With the [pinned Rust toolchain](rust-toolchain.toml) installed, run the
capsule tests. You don't need Firecracker or a guest image.

```bash
git clone https://github.com/plurano/saeptum
cd saeptum
cargo test -p saeptum-capsule
```

Look for `test result: ok.` in each test summary. For example, the
[controller test](crates/saeptum-capsule/tests/microvm_controller.rs) fills
all 64 microVM slots and checks that the controller rejects the 65th request.
No VM boots during this check.

## What is still experimental

Saeptum has no release yet. Both library crates are unpublished.

- [`saeptum-capsule`](docs/capsule.md) checks labels and memory limits for
  microVMs and capsules. It records which capabilities a capsule may use.
  It starts no processes and provides no isolation.
- [`saeptum-microvm`](docs/microvm.md) boots a Firecracker microVM on Linux
  with KVM. You supply the Firecracker binary, guest kernel, initramfs and a
  writable run directory. Firecracker runs under your account without a
  jailer. The tests do not verify isolation on real hardware.
  See the [host requirements](docs/getting-started.md) before booting a VM.

The [roadmap](docs/roadmap.md) lists the WebAssembly engine, Linux runner
using bubblewrap and systemd-run, Kubernetes sandbox and Go binding as
planned work.

## How it works

`MicroVmController::spawn` records an accepted request and returns a VM ID.
Use `get` with that ID to retrieve the `MicroVmInstance`, then pass it to
`RunningVm::start` with your launch paths. Start each instance only once.
The controller tracks requests and cannot detect duplicate launches.

Use `RunningVm::exchange` to send one line to the guest and read one line
back. The runner sets separate time limits for each socket write, for
reading the reply and for each attempt to stop the process. A long request
can take several writes.

```mermaid
%%{init: {'theme': 'base', 'themeVariables': {'fontFamily': 'ui-sans-serif, Segoe UI, Helvetica, Arial, sans-serif', 'fontSize': '15px', 'primaryColor': '#111a35', 'primaryTextColor': '#e2e8f0', 'primaryBorderColor': '#3b82f6', 'lineColor': '#3b82f6', 'edgeLabelBackground': '#111a35', 'tertiaryColor': '#0b1020'}}}%%
flowchart TD
classDef input fill:#0b1020,stroke:#06b6d4,stroke-width:2px,color:#e2e8f0
classDef step fill:#111a35,stroke:#3b82f6,stroke-width:2px,color:#e2e8f0
classDef decide fill:#111a35,stroke:#8b5cf6,stroke-width:2px,color:#e2e8f0
req["MicroVmRequest<br/>Label, GuestMemoryMib, VmmIdentity"]:::input
ctl["saeptum-capsule: MicroVmController<br/>validates bounds and 64-row limit"]:::decide
err["SandboxError refusal<br/>no process or socket started"]:::decide
row["Admitted MicroVmInstance<br/>assigns VmId and VsockCid"]:::step
bin["Caller Launch paths<br/>Firecracker, kernel, initramfs"]:::input
run["saeptum-microvm: RunningVm::start<br/>boots Firecracker with --no-api"]:::step
io["RunningVm::exchange and stop<br/>bounded vsock line, kill and reap"]:::step
req --> ctl
ctl --> err
ctl --> row
row --> run
bin --> run
run --> io
```

## Why Saeptum exists

The [roadmap](docs/roadmap.md) explains why Aegis OS, Epitrop and cluster
tooling need a shared Rust sandbox. Two crates came from Aegis OS.
[`aegis-vesta`][capsule-origin] supplied the bounded controllers and
[`aegis-vesta-sandbox`][microvm-origin] supplied the Firecracker backend.

[capsule-origin]: https://github.com/plurano/saeptum/commit/c2ae195c61806805d1631d5417ab2ce070872a53
[microvm-origin]: https://github.com/plurano/saeptum/commit/c7ca6b01e47b68a807c60b1c2ef12805fa05a5b4

## Documentation

| Page | What it answers |
| :--- | :--- |
| [Home](https://plurano.github.io/saeptum/) | Overview, current scope and sandbox execution flow |
| [Getting started](https://plurano.github.io/saeptum/getting-started/) | First check without KVM and host requirements for `saeptum-microvm` |
| [saeptum-capsule](https://plurano.github.io/saeptum/capsule/) | Request types, limits and reasons a request can fail |
| [saeptum-microvm](https://plurano.github.io/saeptum/microvm/) | Firecracker setup, guest communication over vsock and time limits |
| [Development](https://plurano.github.io/saeptum/development/) | Workspace layout, lint rules, HISS invariants and verification gates |
| [Decisions](https://plurano.github.io/saeptum/adr/) | [Decision records](docs/adr/README.md) and how to add one |
| [Roadmap](https://plurano.github.io/saeptum/roadmap/) | What moved from Aegis OS and which backends, bindings and releases are planned |

## The name

*Saeptum* is Latin for an enclosure or a fenced pen (from *saepire*, to fence
in). It is pronounced SYEP-tum in classical Latin, SEP-tum in church Latin.

## Contribute

Read [CONTRIBUTING.md](CONTRIBUTING.md) and
[docs/development.md](docs/development.md) before submitting a change.
[AGENTS.md](AGENTS.md) names `make verify-all` as the local repository check.
Follow the [security policy](SECURITY.md) to report a vulnerability privately.

## Licence

Licensed under the European Union Public Licence 1.2
([LICENSES/EUPL-1.2.txt](LICENSES/EUPL-1.2.txt)). The repository follows the
[REUSE](https://reuse.software) specification. Fonts under `docs/assets/fonts`
are licensed under OFL-1.1 ([LICENSES/OFL-1.1.txt](LICENSES/OFL-1.1.txt)).

## Checks and community

<!-- markdownlint-disable MD013 -->
[![Standards: HISS adopted](https://img.shields.io/badge/standards-HISS_adopted-06b6d4?style=for-the-badge&labelColor=111a35)](AGENTS.md)
[![Community: Discord hub](https://img.shields.io/badge/community-Discord_hub-8b5cf6?style=for-the-badge&labelColor=111a35)](https://discord.gg/xrNmh56vb7)
<!-- markdownlint-enable MD013 -->

## Governance

<!-- praetor:readme-governance:start -->
Praetor manages this repository's declared governance policy. This managed
block records adoption state; it is not a verification certificate.

**Verification**: `make verify-all` runs the repository's configured
verification cascade.

**HISS Audit**: `praetorctl audit` enforces policy, generated-surface
integrity, and the debt ratchet.

**Context Sync**: `praetorctl compile-context --verify` verifies every
generated agent context against `AGENTS.md`.

**Debt Baseline**: `.standards-baseline.json` anchors the debt ratchet at
0 recorded infractions; audit forbids growth.
<!-- praetor:readme-governance:end -->
