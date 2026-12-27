# Architectural Decision Records (ADRs)

This directory documents key architectural decisions. Records are append-only
like public APIs under HISS-14 (Append-Only ABI & Migration Footers).
An accepted record keeps its number and text; a changed decision is a new
record that supersedes it.

| Number | Date | Title | Status |
| :--- | :--- | :--- | :--- |
| [0000](0000-template.md) | 2026-09-11 | ADR template | Accepted |

## Add a decision

1. Copy the [template](0000-template.md) into this directory. Use the next
   unused four-digit number and a short name such as `0001-guest-boot.md`.
2. Set the status to **Proposed**, add the date and authors, then describe
   the problem, the choice and its consequences. Link any earlier decision
   the proposal would replace.
3. Add a row to the table above and submit both files in the same pull
   request for review.
