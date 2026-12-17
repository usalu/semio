# Sourcing Browser Entry Audit

The open ticket identifies the development entry as `bun run dev:sourcing`, routed through `@semio-tech/framework-os-dev:dev -- sourcing`, serving the s product on port 6081. Launch through the repo interface and inspect the curation editor interactively: Pool, Curated, Preview, and contributions from beams, windows, and slabs. Verify mutations and IO round trips.

The plugin is rooted at `✏️s/🔌️plugins/🪵️sourcing`. Its curation editor contains the `📚️examples/🎬️demo-session` example, with assets and tests; `repo examples list sourcing` finds it. Sourcing modules are contributed via `Contribution::SourcingModule`.

The OS dev activation tests are under `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation`: `📸️prepared/🧪️tests/sourcing-activation.test.ts` validates complete held activation before receipt publication; `🪪️instance/🧪️tests/sourcing-paths.test.ts` checks path limits; `🪪️instance/🧪️tests/sourcing-verify.test.ts` checks component, extension and shared artifact integrity. These are unit-level checks, not interactive UI proof. Use `repo test-file -- <path>` for targeted tests.

The read-only `repo show projects` query failed because there was no published sealed graph; obtain a fresh graph only if needed. No browser smoke test was executed during this audit.

The tracked `sourcing-journey.ts` and `journey-kit.ts` implement an English/German Playwright journey with 17 checks per language: accessible Pool/Curated/Preview/Grid tabpanels, demo stock, grid canvas, curation and count, undo/redo, preview, remove and drag, query/module/typology/minimum filters, sort and aria-sort, example switching, and folder save/reconnect. This is the existing browser baseline. The Rust pane smoke law additionally exercises the demo and curation add/undo/redo/close through the mounted app in both languages.

## Live Browser Observation, December 16

The managed local host returned HTTP 200 on port 6081. An initial English journey loaded before the wire-turn export repair and observed a missing export error; its later failures after cancellation are not product verdicts. A fresh focused English run after the repair returned `ready:sourcing`, found all four tabpanels, and observed only Actions and Utilities in their bodies: no stock rows and no canvas. It recorded no page/console errors or failed HTTP requests. The focused run exited 1. `focused-browser-dec16.ts` reproduces this observation through the existing journey kit; the full bilingual acceptance remains unverified.
