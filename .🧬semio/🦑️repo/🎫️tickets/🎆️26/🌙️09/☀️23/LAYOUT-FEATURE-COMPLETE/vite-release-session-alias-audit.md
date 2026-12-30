# Vite release-session alias audit

## Result

The suspected `path.dirname(sessionPath)` defect was reproduced and repaired in host cut `ecad97e36037`. The original test only asserted the session alias replacement, so it missed that `sessionCatalogRoot` used a second `dirname` and landed one directory too high for the ordinary and held-session cases.

## Exact source evidence

In `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📦️release.ts`, the alias is built as follows:

```ts
ordinarySessionAlias = playgroundSessionViteAlias(playgroundSessionsRootV1(...), plugin)
sessionAlias = localSiteSessionRoot === undefined
  ? ordinarySessionAlias
  : { ...ordinarySessionAlias, replacement: playgroundSessionOutputPath(localSiteSessionRoot) }
sessionPath = sessionAlias.replacement
sessionRoot = path.dirname(sessionPath)
```

The canonical helper in `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts` defines `PLAYGROUND_SESSION_ARTIFACT_KEY` as `🎮️playground-session/🟦️.ts` and `playgroundSessionOutputPath(root)` as `join(root, ...PLAYGROUND_SESSION_ARTIFACT_KEY.split("/"))`. Therefore `dirname(sessionPath)` is exactly the supplied output root.

The two valid layouts are:

* ordinary managed session: `.../browser/release/sessions/<variant>/🎮️playground-session/🟦️.ts`; `sessionRoot` is `<variant>`, while ordinary `sessionCatalogRoot = dirname(sessionRoot)` is shared `.../sessions`.
* isolated/local-site session: `.../browser/release/static-sites/<variant>/session/🎮️playground-session/🟦️.ts`; `sessionRoot` and `sessionCatalogRoot` are the local `.../<variant>/session` root.

`🧰️framework/.../🌐️vite/🧪️tests/🟦️.ts` originally tested only `sessionAlias.replacement` against both fixtures. The extended fixture now also evaluates `sessionCatalogRoot` for ordinary, held, and local cases. Red run `20261227T080312932Z-18499-2w4fz4` demonstrated the old result: `.../block2d/🎮️playground-session` rather than the containing `.../block2d` root. The live repair makes the catalog root explicit and the green run `20261227T080340797Z-19754-tize7c` reports all 16 assertions passing.

The repaired code now derives `sessionCatalogRoot = localSiteSessionRoot ?? path.join(sessionRoots, plugin)` and passes that explicit containing root to `readHeldViteSessionV1`. This keeps `sessionPath` as the nested artifact while making the catalog and held-projection root unambiguous. The held projection then supplies the production inventory; no copy or symlink is involved.

## Run witness and prior integrity

`repo run-record show 20261227T075512069Z-90977-sl8x3k --json` reports the command was still running `build-layout-react-release` with `--source-cu...` (the record truncates the argument). Its output log, read before completion, shows `build` entering `dev:playground:retained-preparation` / `playground:overlay-copy`; it contains no Vite alias error or missing session path yet. This run therefore cannot be used as evidence of an alias failure.

The prior retained Vite output at `.cache/b/p/m/vite/release/782893b4e15ce45f/out` was a generated host artifact. Its earlier browser candidate failure was stale entry/catalog wiring (the bundle lacked `preparedAppBootCatalogV1`/strict prepared-session strings), not proof that the managed session alias pointed at the wrong directory. The managed session must continue to be consumed through `readPinnedPlaygroundSessionV1` and its exact publication digest; copying or symlinking a generated session would weaken provenance.

## Lightweight acceptance options

The ticket’s `stage-layout-catalog.ts` exposes separate `publish-layout-release-component`, `build-layout-react-release`, `generate-layout-release-catalog`, and `stage-layout-release-session` stages. After the 16-assertion alias test is green, the lowest-cost acceptance path is to reuse the already published managed component/session receipts and run the catalog/session stages only; avoid repeating native `publish-layout-react-graph` or full Vite unless a receipt or browser asset digest changes. The script supports a full `--source-cut=<64-hex-digest>` only for the retained build path, preserving exact-input guards. `SEMIO_LAYOUT_RELEASE_SNAPSHOT` can select an existing approved snapshot for component description, but should not be used to bypass receipt validation.

## Recommendation

Keep the explicit catalog-root derivation and the expanded test. Verify the completed run by checking the exact held-session digest and the four protocol files under the explicit root, then run the isolated-site alias test. If a future change alters the artifact key, update `playgroundSessionOutputPath` and the fixture together; do not infer catalog custody from repeated `dirname` calls.
