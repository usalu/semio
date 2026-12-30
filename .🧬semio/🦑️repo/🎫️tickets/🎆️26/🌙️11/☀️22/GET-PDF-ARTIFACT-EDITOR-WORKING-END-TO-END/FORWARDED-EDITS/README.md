# Status (2026-12-23)

Current: `INTERFACE-BATCH-PATCH.md` (incomplete slice) and `INTERFACE-BATCH-ENTRY.md` (design). Host binding (`HOST-BINDING.md`) was rejected. **Do not land `forwarded-edits.patch`.** What follows describes that rejected patch.

---

# Forwarded edits carry their document (prepared 2026-12-23, not applied, not compiled)

Patch: `forwarded-edits.patch` (`patch -p1`). Apply after `IMPORT-SAFETY/import-safety.patch`, before packages B and C. Verified: on copies it applies on top of import-safety and reproduces the edited tree.

## Rule
As `Effect::DispatchAction` leaves its instance, the guest adds the argument `forwardedDocument: "<instance>:<document_incarnation>"`. On arrival, before any handler, an action stamped by this instance with another incarnation is refused with `document.replaced` (new en/de history notice; no existing one fits: `plugin.document-load.changed` speaks of saving). Unstamped, other instance, or no document: admitted. A command that also emits `LoadDocument` forwards unstamped, because its follow-up belongs to the new document.

No plugin changes, and `Effect`, WIT and the invocation schema are unchanged: hosts only carry an argument.

## Evidence
- The counter exists: `ChildComposition::document_incarnation`. It is written in two places only: `commit_store_replacement_candidate` (archive load, merge load, restore, cold pair, file import, picker) and `hydrate_pure_head`. Edits, remote ops, undo and time travel run on the same store and do not write it. So the earlier "no such counter" is wrong.
- Stamp sites are the three places that already post-process every outgoing effect: `📤️emit` (direct dispatch), `🪟️projections` (pending-effects poll), `📬️typed-operation-unit` (mounted operations). There it is taken at tool settlement; a mounted operation whose document changed is cancelled by `typed_operation_document_is_fresh`, so the value is that of the capture.
- Check sites: the three `input_refusal` gates of the manifest receiving (action, command, artifact command) and `dispatch_command_frame` (PureCommand, which the MCP headless redispatch uses).
- Hosts, by reading: browser `hostEffectInvocationV1` spreads `args` on both channels (tested); wgpu builds `ActionDescriptor { args }`; MCP maps every argument key (`action_input_arguments`).
- Browser scheduled re-arms only logged refusals to the console; the patch shows the notice there.

## Versions and generated files
- No wire or channel version changes. The stamp is written and read by the same component.
- Regenerate: `repo run @semio-tech/dsl-derive-rs:generate-schema-index` (new schema `$id` in the kernel shard). Plugin components need a rebuild.

## Files (byte growth; live size before import-safety)
| Crate | Files | Growth | Before |
| --- | --- | --- | --- |
| `semio-framework-kernel` | `🎠️kernel/🦀️.rs`, new `🪪️forwarded-edit/🦀️.rs` | +2382 | 87705 / 262144, 1767 lines |
| `semio-framework-kernel-history` | `📜️history/🦀️.rs` | +215 | 56943 |
| `semio-framework` | `📦️packages/🦀️rust/🦀️.rs` | +16 | 28933 |
| `semio-plugin-runtime-ops` | custody `🛂️manifest/🦀️.rs` | +734 | 233051 (88.9 %) |
| `semio-plugin-instance-typed-ops` | `📬️typed-operation-unit` | +151 | 249033 (95.0 %) |
| `semio-plugin-instance-render` | `🪟️projections` | +200 | 196411 |
| `semio-plugin-instance-dispatch` | `📤️emit` | +153 | 203261 |
| `semio-plugin-instance-commands` | `🚦️actions` | +519 | 139069 |

TypeScript: `🏷️notice-labels`, `⚡️host-effects/🟦️.ts`, `🔁️dispatch-media-and-extension-effects`, kernel vitest config. Data and tests: fixture, schema, Rust and TS law for `forwarded-edit`; one row in the history-notices fixture. `reactor-turn`, `document-media`, `replication-history`, `decl-surface` are untouched.

## Tests
Fixture `🎠️kernel/🧪️tests/🧫️fixtures/🪪️forwarded-edit/🔣️.json` (all requested cases, plus undo, delayed across replacement, loading command).
- Rust, `semio-framework-kernel`: `repo test-rust -- semio-framework-kernel::forwarded_edit::tests::a_forwarded_edit_is_refused_only_after_its_document_was_replaced semio-framework-kernel::forwarded_edit::tests::the_refusal_is_told_in_both_languages`
- Rust, `semio-framework-kernel-history`: `repo test-rust -- semio-framework-kernel-history::history_notices_tests::the_notices_mirror_the_fixture_in_both_locales`
- TS, `@semio-tech/framework-kernel`: `repo run @semio-tech/framework-kernel:test`

Run so far: `bun test` on copies, forwarded-edit and history-notices: 6 pass. Against the live notice table the new notice test fails, as it should. No Rust was run.

## Open and doubts
- **No test drives a real instance** (edit keeps the counter, load raises it, gate refuses before the handler). The fixture takes the incarnations as inputs. It belongs in `semio-plugin-instance-app` and should exist before landing. The TS notice path is untested too.
- **Not covered:** follow-ups that are not `DispatchAction`: extension answers, `requestMediaFrames` and `requestFileOpen` result actions. They can still land on a replaced document.
- **Visible refusals:** stale view continuations (search chunk, animation and evaluation ticks) are refused too and show the warning. Silencing view verbs would be a separate choice.
- **Restore** rebuilds the instance, so the counter restarts. A timer armed before it may be refused although the content is the same, or admitted if the numbers coincide.
- A merge load raises the counter, so delayed actions across it are refused.
- Handlers see the extra argument. A parser that rejects unknown keys, or a test comparing whole `args`, would fail; none was found in the framework path, the plugins were not all checked.
- wgpu's presentation of the new refusal is unverified.
- The stamp allocates one small string that the typed-operation step does not charge to its grant.
- Alternative: a typed field on `Effect::DispatchAction` and the invocation. It needs about 110 Rust constructor edits (mostly plugins), WIT, TS types and `ActionMeta`, plus a channel version step. This patch is the smallest safe step.
