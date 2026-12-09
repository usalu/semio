# Space and Stdio prerequisite custody

The held native capture now supports `--prerequisites` for exactly `semio-hub-space-component` and `semio-hub-stdio-component`. It applies the existing prototype profile, receipt and observed-artifact checks, copies while held, verifies after the owned child exits, and writes the two-file receipt last. The separate prerequisite validator checks its exact roster and observation digest; the PDF descriptor validator still refuses two files. No immutable source cut is asserted.

From the repository root, the managed command is:

```sh
repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/native-pdf-custody.ts --prerequisites
```

The completed command prints the receipt path. Set `PDF_CONNECTED_COMPONENT_CUSTODY` to its parent directory and provide the separate verified `PDF_CONNECTED_COMPONENT_PROOF` for connected activation.

The new language-neutral fixture uses the existing payload and SHA-256 vectors independently generated with Python hashlib, exercises the exact roster and prototype selectors, rejects missing, duplicate and modified artifacts, proves the descriptor consumer rejects two files, and simulates held-child completion and receipt publication. Focused `native-pdf-custody.test.ts` and `pdf-custody.test.ts`: 7 passed. No compiler build was launched.

The original provider-backed capture also accepts `--prerequisites`. It keeps its original issued prototype authority, admitted Cargo provider, held observation, copy digest and recheck path; the two-file result uses the strict prerequisite validator. Its six-file default and `check-authority` route remain. From the repository root:

```sh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
SEMIO_BUILD_MODE=prototype repo --tool=semio exec --projects=os-hub -- repo "$T/capture-pdf-wasm.ts" --prerequisites
```

A neutral selection test covers both exact rosters, authority-only selection and invalid inputs, alongside the independently hashed held-capture fixture. The two custody test files pass 8 tests; this is fixture evidence, not a real provider invocation or compiler build.
