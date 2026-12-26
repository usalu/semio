# 🔎️ Gateway review of the sweep findings (25 December, reading only)

Method: `history.py --tree .cache/live-tree/view` over every file of `🌉️mcp` and the hub's `👷️dev-owner/🟦️.ts` (381 lines in 41 files
missing from the view), then per file: which names and strings are gone from the whole module, and how the view does the same job.

**No real loss found.** Nothing to correct in the view from these lines.

| Item | Verdict | How the view does it |
|---|---|---|
| folder-pair (26 lines, g1-m21 22 15:54) | replaced | pages are still reserved under the caller's grant (`byte_backing_demand`, `with_original_source_effect`), seal and SHA-256 checked, cancel checked; the retained construction-failure owner is gone with the old construction protocol. Same text as `live-next` |
| `💬️prompts` (4) | replaced | newer bodies: session-owned `jobHandle`, `ui_state`/`ui_command` headless, content stamp |
| `📡️stdio/🩺️publication-error` (5) | replaced | bounded renderer (1,024 characters) matching its own tests; same as `live-next` |
| hub `dev-owner` (43) | replaced | `withRetainedDevHubSessionV1` still checks broker, readiness receipt, unchanged publication, session schema, child process, and settles on refusal, cancel and signals. Same size in view, `live-next`, live |
| `🦀️.rs` expected revision, window/mode refusals | replaced | `parse_optional_action_revision`; `target windowId/modeId` refusals |
| `🗿️artifact` revision refusals | replaced | content stamps: "only the current snapshot content is retrievable"; unknown export format refused; untrusted envelope on snapshot and export |
| `🐚️channel`, shell command dispatch, bridge connection state | replaced | replies are matched by waiter on sequence **and** instance (`register_app_frames`) |
| elicitation | replaced | deferred lines and cancellation kept, reads now have a time budget |
| capability builders (`effects`, `policy`, `audience`) | replaced | `catalog_audit::effective_policy` |
| ui job tools, job registry, headless history refusals, inference retention, notify, others | replaced or moved | session-owned job handles, `resource_history`, retained guest inferences |

Own areas beyond the list, view against `live-next`: the same files hold the approval gate, the revision guard, the untrusted
envelope, history mismatch / shortened refusals with recovery copy, `folder.changed`, conditional save, history paging and the
destructive-action marks.

## Two things that differ, neither a lost line
- **Declared arguments:** the law on the view reported one verb, bim `duplicateSelection` `ids`. The handler takes the selection
  when `ids` is empty, so the field is optional: exemption added in `args-law/exemptions.json` (law 0 again). Correction for the
  view: `args-law/install.py --root <tree> [--check]`; law: `declared-arguments/🟦️.ts`. An agent selects with `view_apply` first;
  it cannot pass ids.
- **Not in the view by design:** `undo-other-writers` (on hold), `codec-image`, `guest-printed` (laws not green).

## A limit that never existed (finding, no script)
`artifact_export` returns the whole `contentBase64` inline, however large; only snapshot, state, history and UI answers are paged.
An MCP client gets megabytes in one answer. The correction is paging the export content like a snapshot **and** widening
`artifact_export_output_shape` (Rust, JSON, TypeScript), whose `content` today requires `contentBase64`.
