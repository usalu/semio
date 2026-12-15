# BIM import graph check

Method: `bun build --target=browser` on the BIM entry, `--target=bun` on the vite config and on the dev command (`--external '*.wasm'`). Output under `🗑️generated/import-check/`.

## Errors found
- `🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🟦️.ts:17`: `sessionRef` declared twice in one destructuring (parse error).
- Vite-only specifiers that plain bun cannot resolve (not defects): `@semio-tech/plugin-registry/hub-source/service-worker?worker&url`, `pdfjs-dist/build/pdf.worker.min.mjs?url`, three `...fixtures/...json?raw` imports, root-absolute `/🖼️assets/...svg` URLs in `🎨️.css`.
- Dev command: only optional `chromium-bidi` requires inside playwright-core (not resolvable, optional, not a repo defect).

## Fixed
- dock-assembly `🟦️.ts` line 17: removed the second `sessionRef` from the destructuring (the call argument on line 22 is unchanged).

## Result
- "No matching export": 0 in all three graphs. Vite config graph: 0 errors.
- Remaining: only the vite-handled suffix/asset specifiers above; they need vite to validate.
- Not checked: JSON schema key accesses.
