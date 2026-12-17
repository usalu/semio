# Retained PDF Emitter Reuse

For `stdio-pdf-1-7` React prototype, the root now admits a published emitter only with a full retained source-cut digest. The held preparation includes the emitter Cargo selection even when pinned, and the owner calls `verifyPreparedDescriptorEmitterV1` before support, components, activation or browser launch. That verifier checks the actual pinned product, compiler receipt and index, source root and manifest, toolchain, live source inputs and Cargo inputs. The prepared child receives the same cut with the parent-verified emitter flag removed only when its issued component demand is present. Fresh cuts, other renderers and unrelated original selections retain their existing restrictions.

The active unpinned publisher has not yet finished. Its next `Browser support: canonical selected-mode vendor shims and shard worker published` message occurs after the emitter builder has published the pinned product, verified the compiler-store reader and returned from its custody scopes. Only after that marker, discover candidate pins for the existing source cut with:

```sh
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/discover-cut-emitter.ts .cache/b/p/m /Users/ueli/.lv/o/3f08/c/714d0479ffde
```

The script hashes the binary, `compilation/receipt.json` and `compilation/index.json` in each `.cache/b/p/m/ep/darwin/<generation>` and checks the content-addressed generation key plus the index's exact source root, manifest and prototype mode. Its output is candidate evidence, not a substitute for the live verifier. After selecting the matching `pin` field, the supported retained command is:

```sh
repo capacity run --memory=4096 -- repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype --published-emitter '<binary-sha256>:<receipt-sha256>:<index-sha256>' --source-cut=714d0479ffde72221c11a6a19beb5cc738ff302ac00c87e8b79197d66e442e29
```

The pin is available only if the current builder actually publishes and retains it. Subsequent retirement or changed inputs cause the normal held verifier to refuse reuse. The owner was not stopped or restarted for this change.

The request, proof selection, issued child projection and failure ordering tests passed in light run `20261216T010807453Z-90742-kqu268` (8 tests, 93 assertions), with neutral fixtures and SQLite selection checks. The existing actual verifier extraction suite passed nine cases in `20261216T010312380Z-84390-2d6euc`, including foreign cut, changed inputs, wrong pin, forged proof and changed artifact. These tests do not establish that the current in-flight emitter has finished or that a subsequent browser run has succeeded.
