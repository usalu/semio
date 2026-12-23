# Secret arguments (XLSX protection passwords), 2026-12-22

Edited `Z/integration-7` only. No Cargo, no compile, no `tsc`, no browser. Only law run: the TypeScript one (7 pass).
`X` = XLSX base `✏️editor`, `R` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `E` = `R/📺️renderer/🧑‍🎨engine/🧱️elements`,
`W` = `E/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`, `M` = `🧰️framework/🔨️modules`. Line numbers are of the staged files.

## Marker

`ArgPresentation::Password` (added by integration-6/7) already declares the argument; no new marker or subsystem.
`ActionArgDef::is_secret` names it. `recordable_args` / `recordableActionArgs` drop such keys, also in record arguments, using
the declarations of the action (actions, window-kind actions, commands, mode commands, dialogs by submit or choice action).

## Path of the password (read, not run)

| Step | React | wgpu |
|---|---|---|
| Field | `type=password` (`E/🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx:339`), draft in `UIDialog` component state | `ChromeDialogField.draft`, `W/🎚️chrome-state/🗨️chrome-overlays-and-tour/🦀️.rs` |
| Submit | `OwnedShellDialog` closes, `onAction({action, args})` | `ChromeDialogRequest::action`, dialog popped, `dispatch_action` |
| To the guest | input funnel, JSON invocation to the worker | command invocation to the program bridge |
| Guest | `from_action` puts it in `XlsxSecret` (`X/🗂️sheets/surface.rs:140`); binary codec writes it (`X/🎮️commands/🦀️.rs:132,238`, reads :330) | same |
| Job | `X/🗂️sheets/job.rs:319-365` hashes; only hash, salt and spin count go into the mutation (:300) | same |

## Leaked (proven by source), now fixed

| Where | What | Fix |
|---|---|---|
| `W/🪀️view-panels/🎨️theme-file-import-and-accessibility/🦀️.rs:~181` | The accessibility tree published the draft in clear as `value_text`; the web mirror writes it into the DOM (`aria-valuetext`, input value) | No `value_text` for a secret field |
| `E/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts:~211` | Tutorial recording stored the action arguments; the recording is a downloadable tutorial | Secret keys dropped |
| `E/🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx:75` | Same for `command` events | Secret keys dropped |
| `W/🫧️surfaces/🎓️tutorial-runtime/🦀️.rs:197` (unchanged), called from `W/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs` | wgpu tutorial recording stored the arguments | Caller hands over recordable arguments |
| `R/🌉️mcp/📒️audit/🦀️.rs` | `agent-audit.jsonl`: `confirmation` was not a redacted key, so an agent call wrote the password in clear (also for denied calls) | `confirmation`, `passphrase` added |
| `R/🌉️mcp/🔀️dispatch/🦀️.rs:~295` | `input_hash` was blake3 of the raw arguments: an offline-guessable password hash in the log | Hashes the redacted arguments |
| wgpu `ChromeDialogRequest`, `ChromeDialogField` | Derived `Debug` printed drafts, staged and seeded values (no printing call site found) | Manual `Debug` without values |

## Latent (proven path, no XLSX secret takes it: its secrets are dialog-only), fixed

Staged command and action-pane forms are mirrored to the agent shell state, drafts included
(`E/🏛️ShellHost/🪞️agent-shell-state/🟦️.ts:~110`, `W/🚰️frame-pumps/🪞️agent-shell-state/🦀️.rs:~180`). Secret keys are now left out.

## Looked at, nothing recorded (source)

Command log rows have no argument field (`R/🔌️plugin/📜️declaration/🎮️command/🦀️.rs:161`); input ledger rows keep controller and
action only (`E/🏛️ShellHost/🎯️input-ledger/🟦️.ts`); refusal console lines print action and reason; XLSX refusals carry no value;
`XlsxSecret` prints as `XlsxSecret(…)`; mutations, hence event store, outbox, replication and undo, get hash, salt and spin only;
in the XLSX sources only `job.rs` reads `secret`; no local storage write in the shell store.

## Still open

| Item | Status |
|---|---|
| Opt-in guest trace (`R/🔌️plugin/🧬️schema/🎞️guest-trace/🟦️.ts`) records raw component calls, command bytes included, and posts them on a worker fault | Proven by source, not fixed: the arguments are opaque bytes there |
| The audit redacts by key name only; a plugin secret named otherwise (`pin`) is written when an agent calls it | Not fixed: the gateway catalog does not carry dialog argument declarations |
| Prepared agent actions keep the raw input in memory until invoked | Seen, lifetime not traced |
| Plaintext copies in JS strings, the wire buffer, the job's `raw` bytes and `XlsxSecret` clones are freed, not zeroed | By reading |
| Secret typed into a command or action-pane form stays in the shell store until the form is reset | Suspected from the reducers; not traced to every reset |
| `noteShellCommand` detail (OS commands) is not filtered | No OS command declares a secret |
| wgpu web mirror element is `type=text`: text an assistive technology types there stays in that DOM input | By reading |
| Crash reports, telemetry, presence | No argument sink found by search; not traced exhaustively |

## Laws

Fixture `M/🧩️action-argument-resolution/🧪️tests/🤫️secret-args/🔣️.json`.
`…/🤫️secret-args/🟦️.ts` (lodash `omit` as oracle; run, 7 pass); `M/🛂️manifest/🧱️app-surface/🧪️tests/🤫️secret-args/🦀️.rs`
(builds the declarations itself, so `action_arg_declarations` has no Rust law); one law each in the wgpu chrome overlay tests and
the audit tests. Unrun: all Rust. No law drives the tutorial recorders, the agent mirrors or the accessibility tree end to end.

## Changed files in `Z/integration-7/tree`

Already staged: `W/🎚️chrome-state/🗨️chrome-overlays-and-tour/🦀️.rs`, `🧰️framework/📦️packages/🦀️rust/🦀️.rs`.

Added with `repo land checkout`, then edited:
- `M/🧩️action-argument-resolution/🟦️.ts`
- `M/🛂️manifest/🧮️arg-schema/🧾️action-arg-definition/🦀️.rs`
- `M/🛂️manifest/🧱️app-surface/🦀️.rs`, `…/🧭️layout-and-action-resolution/🦀️.rs`
- `W/🪀️view-panels/🎨️theme-file-import-and-accessibility/🦀️.rs`
- `W/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs`
- `W/🚰️frame-pumps/🪞️agent-shell-state/🦀️.rs`
- `E/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts`, `…/🔎️command-bar/🔸️command/🟦️.tsx`, `…/🪞️agent-shell-state/🟦️.ts`
- `R/🌉️mcp/📒️audit/🦀️.rs`, `…/📒️audit/🧪️tests/🔬️quick/🦀️.rs`, `R/🌉️mcp/🔀️dispatch/🦀️.rs`
- `E/🐚️Shell/🧪️tests/🔬️wgpu-chrome-overlays-tour/🦀️.rs`

New: the three `🤫️secret-args` files above. No XLSX source changed.

## Targets

`cargo check`/`test` of `semio-framework-manifest-app-surface`, `…-arg-schema`, the framework root, the wgpu shell crates and
`semio-os-mcp` (foundation and gateway); `tsc` of the renderer.
