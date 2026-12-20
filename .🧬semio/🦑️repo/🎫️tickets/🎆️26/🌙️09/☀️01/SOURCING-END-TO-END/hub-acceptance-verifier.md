# Hub Acceptance Verifier

Run from the repository root, after an independently owned Hub has started and its data root is known. Assign `T` to this ticket directory and set `S_PRESENCE_HUB_DATA` to the absolute owner data root without displaying it:

```sh
repo tools exec --light bun -- "$T/hub-acceptance.ts"
```

The single JSON result is safe to display. The tool checks loopback health and readiness without displaying their bodies, delegates retained producer verification to `readTrustedCatalogPublicationProvenanceV1`, binds the exact requested profile and selected package identities, hashes, public index, canonical manifests and each manifest file to the active generation, then rechecks the owner pointer. Manifest file bytes are checked using the repository's length, SHA-256 and BLAKE3 verifier. It reports separately which of the three named Sourcing extensions are verified as individually selected extension packages and which are absent. Append `--strict-extensions` to require all three. It does not authenticate users or verify a cryptographic signature. Run the separate bilingual browser acceptance described in `hub-live-acceptance-audit.md` for authenticated collaboration.

The synthetic fixture is run with:

```sh
repo tools exec --light bun -- "$T/hub-acceptance-test.ts"
```

It uses the existing language-independent plugin-module JSON fixture, compares Node SHA-256 with Web Crypto, verifies both five-root and extension-bearing success paths, strict extension refusal, and rejects generation, extension role, component digest, missing package and modified-byte cases. The empty-data-root runner entry returns only a generic failure and performs no network request. No live Hub was contacted or started.

## Gap

The current materialized publisher constructs `selectedClosure` from the requested selection and emits `role: "plugin"` for each selected package (`🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts`, around lines 319–350). Its separate component preflight checks extensions but does not establish their publication. Absence of extension publication therefore appears explicitly in the report and fails the opt-in strict gate; extension browser builds require separate Sourcing dev launcher acceptance. The synthetic success case does not prove a live publication. Provenance hashes and a public index are not a cryptographic signature. The live path, ownership binding and browser journey remain untested against an actual Hub.

Current invocation (December 16): run `hub-acceptance.ts` without flags; extension identity and served-file verification are mandatory. The earlier flag reference documents the historical behavior.
