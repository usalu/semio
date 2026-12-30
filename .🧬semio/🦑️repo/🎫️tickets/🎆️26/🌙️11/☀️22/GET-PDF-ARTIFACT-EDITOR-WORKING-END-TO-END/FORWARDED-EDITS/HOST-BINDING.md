# Host binding (third way), checked 2026-12-23: not built

`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

## Replacements and what the host sees
| Replacement | Started by the host | Guest reports the commit |
| --- | --- | --- |
| Archive load, merge load (also `LoadDocument`, folder reload) | yes, `P/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🦀️.rs:21`, `:40` | no; a later poll, `:45-58` |
| File import by pages, `MediaIn` | yes; commit is `P/📜️declaration/📥️natural-file/🦀️.rs:408` → `P/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs:138-140` | no; only the operation's completion |
| Picker publication | yes (paged media); commit `…/📬️typed-operation-unit/🦀️.rs:748` | no |
| Cold pair | yes | terminal ingress status, later turn, `P/⚛️reactor/🔄️turn/🧊️cold-pair-loads-and-process-pool/🦀️.rs:56-76` |
| Restore | yes (new activation) | success reports nothing, `…/🧊️cold-pair-loads-and-process-pool/🦀️.rs:142` |
| Pure head | yes (`PureCommand`) | with the command result |

## Verdict
**Raising the counter on the report is not exact.** The commit (`P/🪜️maintenance-ladder/🦀️.rs:635-673`) returns only lifecycle progress: no turn result reports it. A held follow-up can be compared and sent between the commit and the later report, and lands on the new document. No existing value replaces the report: history patches carry no document identity, and the archive window witness also moves with every edit (`P/🧵️instance/🪢️members/📥️staging/🗃️document-load/🦀️.rs:70-72`).

**A bracket would be safe, if complete.** Raise at every start and again at every terminal answer, and refuse a binding taken in between. Every replacement found above is started by the host, so no commit report is needed. Cost and limits:
- Hooks at every start and terminal in the browser (shell and store worker), wgpu (`ProgramBridge`, shell) and MCP. A missed hook admits silently. Not sized beyond that.
- A failed or cancelled import also refuses what was held across it.
- Continuations the new document emits before the terminal answer are dropped.
- Unproven: that no effect of the old document can still be queued in the guest's effect outbox after the terminal answer.
- A restored or reopened window is safe: the activation identity is new.
