# 🚦 E2E Readiness (11-29 09:15, Haiku audit)

- `bim-react` (:6302) runs `repo ./📜️script.ts dev playground bim react prototype` from the repo root; serves `s.bim.model@1/*#editor` via `✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🧬️schema/🔣️.json`.
- **Blocker:** no bim guest wasm on disk (`semio_hub_bim_component.wasm` absent; fixture `componentDirectory` `…/🦀️rust/dist` missing).
- `@semio-tech/bim-plugin:test` depends on `semio-hub-bim-component:component`, calls `requireBimGuest` (`🪪️guest-digest.ts`), then cargo-tests `semio-hub-bim` + `semio-hub-bim-component` with `SEMIO_BIM_GUEST_COMPONENT`.
- Descriptors: committed `🧩️component/🔣️.json` (1.0 MB) and fixture: 0 duplicate ids (the `stdio.ifc.2x3` ×4 duplicate is gone after regeneration).
- Order: guest component build → `bim-plugin:test` → `stdio-bim-plugin:test` → dev server → `guest-instance-check` (Chromium editor + viewer check).
