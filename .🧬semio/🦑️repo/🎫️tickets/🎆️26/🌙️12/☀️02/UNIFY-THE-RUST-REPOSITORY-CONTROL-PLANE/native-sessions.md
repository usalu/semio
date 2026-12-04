# Native Agent Sessions

`repo session list` and `repo session open` dispatch through the Rust entrypoint using the process module's shared session policy and records. Rust uses the same machine registry, worktree-key and session-ID algorithms, record and activity sidecar, per-session directory lock, capability, resources, and ledger. Current and all-worktree JSON expose liveness and weighted capacity. English and German list and open text use the original message catalog.

Open accepts an explicit agent, client environment, MCP connection identity or attributable ancestor. An unqualified open attaches to a valid inherited `SEMIO_AGENT_SESSION` address, including across worktrees. It exports the same address for child processes and preserves stored capabilities on reattachment. Rust reports an error if it cannot persist a new session. The TypeScript adapter can synthesize an in-process session on a failed ownership write.

Native run accounting uses the launcher schema for run ID, command, status, exit code, output, and ticket reference. MCP's build runner already calls the current executable with `session open --json` and explicit agent or connection ownership options. The native entrypoint satisfies this call directly.

## Verification

- Nine isolated Rust tests passed using the production session, store, ancestry, run-record, and version modules. The shared language-neutral fixtures cover identity precedence, client names, ancestry formats, session liveness, budget allocation, and run IDs. Rust store tests verify that concurrent attachments preserve both owner anchors, the existing capability, and the single open event.
- Twelve native process vectors passed against the pinned Bun TypeScript command using one registry. The real Rust binary ran from a directory with no sibling launcher and with only system utilities on PATH. The comparison covered current and all-worktree lists in English and German as exact text and structured JSON, plus inherited-address reattachment and shell export with capability preservation.
- Two earlier full crate verification attempts were terminated during unrelated live-worktree dependency recompilation. The executable above was subsequently available from the shared entry build.

## Status and Close

`repo session status` and `repo session close` now dispatch through the same Rust entrypoint. Status resolves the explicit ID or inherited identity, joins the lease registry and arrival queues, reads current-format live host grants, and counts the session's sandbox directories. It reports token presence without exposing contents. Native status reads these stores directly and avoids a host resource sample when it only needs live ownership counts.

Close rechecks state and owner process liveness while holding the existing session lock. A live attributed owner is refused unless forced. Reclamation keeps active sandboxes and removes abandoned ones. On macOS, attached images are matched by backing path and detached deepest first. A failed busy detach keeps the image and its sandbox. Forced close removes the session identity, activity marker, and token even when a sandbox is kept. Dead collection records both close and collect events in the existing ledger.

- Thirteen Rust tests passed using edition 2021 production modules. The shared neutral sandbox fixture also passed seven expectations against the pinned Bun implementation. Cross-target Cargo checks for Windows GNU and Linux GNU succeeded in the integrated build. Runtime execution was verified on macOS.
- Twenty no-companion Rust and TypeScript command vectors passed, including German and English status, active and foreign grant records, token presence, live-owner refusal, forced close and dead collection. An isolated checkout also verified a registry-owned lease, duplicate queue suppression, a queue-only holder, an exclusive blocking head, and the public run record's finished state, ticket reference, exit code and matching output.
- An additional repeat exposed a near-boundary mtime where Bun's floating-point stat projection rounded to the next millisecond. Rust now uses that projection for shared session timestamps, with a Rust regression test for both sides of the boundary.
