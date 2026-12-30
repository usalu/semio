# Canvas retained draft copy failure

The retained draft remains selectable and reachable in sequential keyboard order after the fallback is offered. Missing or rejected clipboard writes display localized English/German recovery instructions associated with the text field; the user can select and copy using native browser commands. The copy handler does not focus an element. It invalidates pending writes on draft edit, retry, discard, and unmount, and checks field identity and text before displaying a late failure.

The language-neutral JSON cases and JSON Schema cover success, absent API, denial, and late rejection after editing or replacing the draft. Ajv independently validates the fixture; `dom-accessibility-api` computes the description; Testing Library user-event drives Shift+Tab navigation. The red run `20261229T220454663Z-22448-gqswn0` reproduced the missing API exception and inaccessible tab order. The focused run below passed 10 tests including the existing Escape tests:

```sh
repo tools exec --light vitest -- run --root '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔤️type-ahead' --maxWorkers=1 --no-cache copy.test.tsx 🟦️.test.tsx
```

Run `20261229T220756458Z-53601-qzl68e`, 2 files and 10 tests passed. This is a jsdom test of the actual hook, not a real browser or operating-system clipboard permission test; no full site build or compiler was run.

## Shared source hashes at handoff

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔤️type-ahead/🟦️.tsx`: `f0e40d7fbff06ab9db1e0a3620f2db432890b138a3da8edab3aa3a1d8a00d442`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx`: `749a26d9b691bf2ffe5d24bfe7558c2cb08c5c6f10bede21f22cac737a86e292`
- `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts`: `5aee058e63b497fd81775731efcefc762d46bc4a9dc86b6cb341203b83682c56`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔤️type-ahead/🟦️.test.tsx`: `ce7d3819d0e499e592bfdd8efe7b5b5c15397d9017d87c8acaaeb07993f9b00f`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🔤️type-ahead/🟦️.tsx`: `65b93d9b82ba0fc57e9e70b0bb5016a8bcce3e76a8ec94de288431e520cfc0f0`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔤️type-ahead/🧪️tests/🕰️late-editor/🟦️.tsx`: `0ac3041d5f63588ee6a7a9bb36411973e33c1885237613920f5d3ab105ca49be`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔤️type-ahead/🧪️tests/copy.schema.json`: `6792dd67bc2aa807c1ede70bbf9e315f81fa3c94dc17225666438374b1447854`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔤️type-ahead/🧪️tests/copy.cases.json`: `bdc4e55ea08968e9db59d731b7f5f5ee5597dfda5189d86a6af6334214d74043`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔤️type-ahead/🧪️tests/copy.test.tsx`: `0819d99ab59fd35ea271ad1d2a12ae85160e292a5e5a2deb97d29f990f68d9c9`

## Isolated real Chrome verification

Run `20261229T221108712Z-90611-ordv42` passed one browser harness with 72 assertions. It exercises the real hook in installed Chrome, retaining the existing Escape and unrelated-input scenarios. A page-local synthetic clipboard supplies missing and rejected APIs; no system clipboard is accessed. The English missing-API and German denial paths display their actual catalogue text in a visible alert associated with the retained text, preserve focus, and permit keyboard navigation and native selection. A delayed rejection after discard and replacement of the same text does not show an alert or move focus. This does not verify operating-system permissions or an actual clipboard write.

```sh
SEMIO_FLOW_TEST_BROWSER_CHANNEL=chrome repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/site/canvas-type-ahead.browser.test.ts'
```

The canonical `UiTranslationSchema` now declares both `host.textInputCopyFailed` and `nodeGraph.inputInvalid`, which were already present in both content-host catalogues. The browser test reads the actual English and German copy text and independently checks the operator-invalid catalogue strings. TypeScript compilation was not run.

- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/site/canvas-type-ahead.browser.test.ts`: `127fa58255f83b45aa6a98e88f1b96cd3ff9ef572f59dbaee06699647416f840`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/🟦️.tsx`: `a6e9255685d09b6fa58dba3cd908c054dfc75c626ed1df9368077e092c6b70fc`
