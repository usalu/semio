# Draw End-to-End Verification

## Development Host

`repo dev playground draw react prototype --source-cut` built and served Draw on macOS at `http://127.0.0.1:6064`. The start prepared Surface, editor and graph Wasm before the browser host opened. It used the standard capacity gate and retained source checkout `0493f01b9a5994a7f8deacf2c99aead97f0ecbdd504ba3f49fbe8c9e73b92a4e`.

| Published evidence | Value |
|---|---|
| Model generation | `4a85486e9e4581edb5c5e063` |
| Component SHA-256 | `491ec3fced5788752d493395d65989050c920ecb243fdccce381c80a683a2d63` |
| Component source digest | `66968b15b160b13d2f21882327459cfeac81273a7845104124be6bf551ce42c2` |
| Semantic descriptor SHA-256 | `c232bd50049f4106e6689bd626321e1d7e2c3b4b1ada080b24d4711ed9d1ca46` |
| Served primary core SHA-256 | `8df55c0e4c1713546b55bd40756ec86407cf10ca13bf773a9468a62e4091da35` |
| Served second core SHA-256 | `fa8a4a719f45353a515c5b113a3da4dbb130d9069073c9f8718bc5955f63d43b` |
| Served third core SHA-256 | `c2276b1aac75d4898a96db4863f1ad76aae6f3ed781bb9b1a5a7c9c8130a47d7` |

The canonical model and browser module verifier returned current against that exact checkout. The authored JSON and semantic Pack, the served receipt and the three served cores matched their published identities. [Publication record](publication-dec09-current.md)

## Browser Journeys

The English and German editor journeys passed their before and after checkpoints using the same model generation and HTTP bytes. The browser exercised the drawing, history and clipboard actions, app persistence, PDF export and reopen. Independent PDF rendering measured 289 changed pixels in each 200 × 200 export. Reopening rendered the exported pixels exactly. The authored catalogue check waits for the full ten kinds while the demo opens. The [browser bracket](attest-draw-cut.ts) holds the checkout and checks the published identities around each journey.

The English and German viewer journeys passed against the same held host. Each exercised the viewer canvas and restored the original editor document and space. The browser itself requested all three published Draw cores and verified the exact URL, status, size and digest of each. The independent [viewer bracket](viewer-cut-proof-dec10.ts) rechecked the model, browser receipt, semantic descriptor and streamed cores before the first journey and after each locale. Its native Node test client ran under a standard 1536 MiB repository capacity grant.

## Native and TypeScript

The Hub native suite passed three surface tests on the same held checkout. These verified editor and viewer dialect parity, serializer retirement within the original grant, and viewer immutability. The separately selected component library passed its descriptor freshness test. Both test executables used the repository's 64 MiB stack setting. [Native test record](native-recheck-dec09.md)

The Draw TypeScript suite passed 718 tests and strict type checking. The independent oracles passed 69 Ajv field-patch cases and five browser PDF cases. Sharp SVG rendering agreed with the neutral painted hit-test cases, including the empty center of the stroked ellipse at three grants. The React Scheduler bootstrap and publication-authority checks also passed. [Development and verification history](draw-verification-dec09-codex.md)

## Shared Repository

The fleet reported no eligible worker for the whole native test request. The local managed route ran the tests. The Wasm build reused 359 cached units from the fleet.

The shared replica conflict journal recorded 57 conflicts on these touched paths over a two-hour sample. The losing records included the exact browser test harness, native runner, schema and fixture bytes. The native runner's final focused suite passed three tests with 690 assertions after reconciliation. Its [saved patch](native-runner-held-source.patch) records the verified changes for recovery if another replica write displaces them. Browser and native verdicts apply to the retained checkout identified above. The package registry reported zero errors and one missing shipped-release warning. A separate broad capacity test reported the existing format-7 fixture fingerprint mismatch.

An intermediate repository launcher crashed because two shared-worktree policies had not arrived with their consumers. The concurrent restoration was checked against the existing fixture with strict Ajv validation, including eight event-daemon vectors and eight echo-revert vectors. [Shared-worktree schema check](shared-worktree-ingress-schema-check.md)
