# `interface-batch.patch` (2026-12-23): INCOMPLETE, do not land as the batch

It holds the record law only. It applies on host-fault-effect, small-fuel, import-safety, view-only-pdf, remote-delivery, receipt-race and import-lane, in that order (verified on copies). `forwarded-edits.patch` stays rejected.

## In the patch
- `🎠️kernel/🪪️forwarded-edit`: the bounded record table, `document.replaced` and `document.forwarding-full` with English and German notices. Nothing calls it yet.
- One fixture (14 cases) with schema, read by Rust and TypeScript.

Run: `bun test` on copies, forwarded-edit and history-notices: 5 pass. Rust not compiled or run. TypeScript here is a model of the table, not a host.
- `repo test-rust -- semio-framework-kernel::forwarded_edit::tests::each_case_ends_as_recorded`
- `repo run @semio-tech/framework-kernel:test`
- `repo run @semio-tech/dsl-derive-rs:generate-schema-index` (new schema `$id`)

## Missing
`P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.
1. Records on the instance; minting at the three stamp sites (`📤️emit`, `🪟️projections`, `📬️typed-operation-unit`) for dispatch, file open and media frames; replacement counter as the document value.
2. Gate after `input_refusal` in the custody manifest and `dispatch_command_frame`; silent for `view_only` verbs.
3. `forwardedRequest` on the envelope and `PureCommandRequest`; echo in browser, wgpu and MCP.
4. Extension answers and task results.
5. Real-instance tests (PDF harness): crash and restore with the same instance id, file dialog open across an import, delayed action, ordinary concurrent edit.
6. Version step.

## Decisions on the two weak points
- A file or media record ends on: last chunk of the last file (`chunk + 1 == chunkCount`, and `index + 1 == total` when present), `doneAction` or `fallbackAction`, `importAbort`, or instance close or restore. A cancelled dialog sends nothing: the next request for the same action supersedes its record, and a late delivery of the old one is refused visibly.
- Bound 256. Records of replaced documents are dropped first (they could only be refused anyway). If it is still full, the new forwarding is refused with `document.forwarding-full`; no live record is evicted.
- Silent besides `view_only`: forwardings from the pending-effects poll, and a verb forwarding itself (search, animation, evaluation). The guest knows both at record time. A refused file record speaks once.

## Version step, when items 1 to 5 exist (all 26 today)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json` (`channelVersion`)
- `…/📡️spr/🧵️channel/🦀️.rs:28` `CHANNEL_VERSION`
- `🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts:14` `APP_CHANNEL_VERSION`
- `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts:16` `BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION`
- `🧰️framework/🔨️modules/📇️directory/🧬️schema/📂️document-open/🟦️.ts:26` `DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1`
- Followers: `🧰️framework/🔨️modules/🛂️manifest/🔖️channel-version/📇️consumers.json` lists them (catalog-package fixture, descriptor codec test, and the three TypeScript files above).

Commands, `@semio-tech/framework-os-dev`: `channel-version generate` then `check` (`repo run @semio-tech/framework-os-dev:channel-version-check`; the exact generate target was not confirmed), then `channel-version-descriptors-check`.

## Plugins
Every plugin must be built and described again: `repo run workspace:components describe <plugin> --profile prototype`, about two hours in total per `INTERFACE-BATCH.md`. No plugin source change is needed by design: `Effect`, WIT records, `ActionMeta` and `CommandInvocation` keep their shape, and no plugin file builds `PureCommandRequest`. Not proven by a compile.
