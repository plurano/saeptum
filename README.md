<!--
SPDX-FileCopyrightText: 2026 Lusoris <lusoris@pm.me>
SPDX-License-Identifier: EUPL-1.2
-->

<!-- markdownlint-disable MD013 MD023 MD033 MD036 MD041 -->
<div align="center">
  <p>
    <img src="docs/assets/saeptum-readme-banner.svg" alt="Saeptum — Rust library for running a job inside a sandbox with fixed bounds" height="120" />
  </p>

Saeptum is a Rust library for programs that run untrusted or heavy jobs inside a sandbox with fixed bounds.

[![Release: none yet](https://img.shields.io/badge/release-none_yet-94a3b8?style=for-the-badge&labelColor=111a35)](https://plurano.github.io/saeptum/roadmap/)
[![CI](https://img.shields.io/github/actions/workflow/status/plurano/saeptum/ci.yml?branch=main&label=CI&style=for-the-badge&labelColor=111a35)](https://github.com/plurano/saeptum/actions/workflows/ci.yml)
[![Licence: EUPL-1.2](https://img.shields.io/badge/licence-EUPL--1.2-3b82f6?style=for-the-badge&labelColor=111a35)](LICENSES/EUPL-1.2.txt)

[Documentation](https://plurano.github.io/saeptum/) · [Getting started](https://plurano.github.io/saeptum/getting-started/) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Decisions](docs/adr/README.md)

</div>

Requests are checked against fixed limits: memory and labels for microVMs and
capsules, capabilities for capsules. Each wait has a time budget: one socket
write to the guest, reading the answer, and one attempt to stop the process. A
long request can take several writes.

> **Status:** early, no release and no published crate yet.
>
> - `saeptum-capsule` checks requests against fixed limits. It starts nothing
>   and isolates nothing.
> - `saeptum-microvm` boots a Firecracker microVM on Linux KVM. You supply the
>   Firecracker binary, the kernel and the initramfs. It uses no jailer.
> - Planned, not built: a WebAssembly engine, a bubblewrap runner and a Go
>   binding.
>
> Each crate's documentation states how far its isolation goes; nothing here
> promises more.

## Why

Separate sandbox implementations grew in Aegis OS and Epitrop, and cluster
tooling would need another. Saeptum gathers bounded job sandboxing under one
Rust library so each caller replaces its copy once a release covers it. Every
table cap, memory range, identifier length and wait for a guest reply is an
explicit constant or validated type, and admission (`saeptum-capsule`) stays separate from KVM
process execution (`saeptum-microvm`).

## Start

Run the tests of `saeptum-capsule`. They need the pinned Rust toolchain and no
KVM:

```bash
git clone https://github.com/plurano/saeptum && cd saeptum && cargo test -p saeptum-capsule
```

Every line that starts with `test result:` should say `ok`.

## How it works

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

## Documentation

| Page | What it answers |
| :--- | :--- |
| [Home](https://plurano.github.io/saeptum/) | Overview, current scope and sandbox execution flow |
| [Getting started](https://plurano.github.io/saeptum/getting-started/) | First check without KVM and host requirements for `saeptum-microvm` |
| [saeptum-capsule](https://plurano.github.io/saeptum/capsule/) | Bounded controllers, fixed limits, main types and non-goals |
| [saeptum-microvm](https://plurano.github.io/saeptum/microvm/) | Firecracker KVM runner, hybrid vsock exchange, deadlines and limits |
| [Development](https://plurano.github.io/saeptum/development/) | Workspace layout, lint rules, HISS invariants and verification gates |
| [Decisions](https://plurano.github.io/saeptum/adr/) | Index and rules of decision records; none is recorded yet |
| [Roadmap](https://plurano.github.io/saeptum/roadmap/) | What moved from Aegis OS and which backends, bindings and releases are planned |

## The name

*Saeptum* is Latin for an enclosure or a fenced pen (from *saepire*, to fence
in). It is pronounced SYEP-tum in classical Latin, SEP-tum in church Latin.

## Contribute

Read [CONTRIBUTING.md](CONTRIBUTING.md) and
[docs/development.md](docs/development.md) before submitting a change.
[AGENTS.md](AGENTS.md) names `make verify-all` as the local repository check.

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
