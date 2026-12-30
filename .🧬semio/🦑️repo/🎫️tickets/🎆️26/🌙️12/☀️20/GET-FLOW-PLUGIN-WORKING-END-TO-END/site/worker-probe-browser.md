# Packed bootstrap Worker probe in Chrome

The production-generated classic bootstrap ran on isolated loopback pages in installed Chrome. Native Worker creation and the remaining native prerequisites (Wasm Suspending, promising, compileStreaming, and DecompressionStream) were present; no unsupported notice appeared. A page-local synthetic Worker read `options.type` as `module` and then threw; the same generated bootstrap showed one visible English localized alert and marked the document unsupported. No Worker or Wasm capability was substituted for the native page. This is a bootstrap feature-probe test, not a Flow candidate or full engine acceptance.

```sh
repo tools exec --light bun -- test './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/site/worker-probe.browser.test.ts'
```

Run `20261229T221319026Z-14729-rdhq8d`: 1 test passed, 8 assertions, no page errors.

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts`: `f5e4c67bc816ee709792a74cbc41a0e05d9acf3c6a38abfcdb8ae30590f30a1c`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/site/worker-probe.browser.test.ts`: `dac065b527a22a890532e833ffe4aa8b0a7010fdbbccfa5a3f27f6ee45b74657`
