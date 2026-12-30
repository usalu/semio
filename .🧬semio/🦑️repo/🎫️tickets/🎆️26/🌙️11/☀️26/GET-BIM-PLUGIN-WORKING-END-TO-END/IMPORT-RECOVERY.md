# Import recovery

- Restored `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🧵️stream/🟦️.ts` create-only from g1-m01. Donor and restored SHA-256: `8443478e797f3bd162c807c68d8364d4846f96b40425eb5e8587cdea42263c3a`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🖱️viewport/🟦️.ts` was missing on g1-m01, g1-m02 and g1-m18, and under `.cache/f/w/*/t` held snapshots. Its importer is `🖋️InkCanvasHost/🧰️ink-session-state/🟦️.ts`.
- ZIP bundle unit suite passed: 2 tests, 1111 assertions; `repo test-file` confirmed its 405 inputs remained unchanged on the live tree.
- Additional viewport reads were missing on g1-m05/06/07/08/10/11/12/14/16/17; g1-m03 refused and g1-m09/13 were unreachable. A wider `.cache/f` and ticket search found no matching source.
- Blocker reporting failed: `blocker.store: corrupt event log: g1-server staged append size`.
- Recovered viewport module create-only from g1-m21; donor and restored SHA-256 `3fac852f5b8b8fa96511075be9dc6c8f200b5904433770196ccd85534ef644b4`. g1-m20 and g1-m22 lacked it.

## Flow receipt import

- Restored the authored g1-m21 `📸️snapshot/🪪️flow-grant/🟦️.ts` and companion schema after confirming live files matched expected previous hashes. The donor adds the receipt API, live holder custody, and receipt policy; the publication dependency already matched.
- Restored SHA-256: TypeScript `cba84fa510f3c1b0c495df0b5c98d8476f15c191d77b76b2a7c268a8f505f88e`, schema `aa88b08b14b19774194b354154fda2b943a12768c02604d74e31d9987303bab9`.
- Focused Bun link probe resolved both `withSnapshotFlowReceiptV1` and `recordSnapshotFlowGenerationV1` to functions.

## Flow prerequisite outcome

- Restored the g1-m21 `📥️caller/🎯️flow-task/🟦️.ts` after checking the live SHA-256. The donor differed only by the missing `flowPrerequisiteOutcomeV1` export. Restored SHA-256 `22b53728a6d04d6c00a58a1bea2c02b979316a8f516964ce1096196ab9e1e0b7`.
- Retried the exact failing isolated Bun suite: 5 tests and 30 assertions passed, no linkage errors, run `20261228T084616799Z-40092-2usrh8`.

## IFC prototype imports

- Restored `slab-opening.ts`, `slab-cut.ts`, and `draft-history.ts` create-only from g1-m18 under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype`. Its `app.ts` matches the live importer SHA-256 `fd7fc1ee979dcbb9c49b6251db6a6cf9aacd2b4301c6e52f64715ae4f31d0490`.
- Donor and restored SHA-256 values respectively: `cabec65e34c9f0bbb420ccd3e5215e8a91c3e4f2db0006bc8f19786500eb1340`, `5d33f35d387b81ef4923d31d33f7a95ef77e6008c9fda0f0d1f919a672150e42`, `beb75425f4c14611f3b55ca3c703f65aa284581761b7306e0cd0bf7e7309b351`.
- Light Bun probe resolved all ten runtime exports imported by `app.ts` to functions, including immediate dependencies; run `20261228T085158307Z-54787-b8uqt3`.

## Browser-site generation owner

- Restored the authored generation owner and five direct or transitive companions create-only from g1-m21; the live `browser-tools/🟦️.ts` importer matched the donor SHA-256 `b33ff999790e007b8547fc719a8a30c70b510d69a89df9b274c22ffa93b661f8`.
- Owner SHA-256 `f51bd9eacf4e6a5a07cb070fef212bee5e8c66f1f372341ba7bb0fceca68de27`; artifact generation reader `1dc0642e2d5549834a6e21fbc6d1cdfad8570d562d549a49655a097a30c8bb52`; generation schema `2114c8009f11e2e09af24dad9376fb7774f137a4f4ab171d7e06c2553d70447b`; selection owner `728490b2654651f757e4c0ab84ec2ab061dc0fc6070a3898cbbccb3662cc73e7`; reader schema `1b48747def9a9dbacbb93b2042a297ada4a801e0c56f9892c2065f1d46bde4a9`; selection schema `70793323d86f9bec8c5f2967fd0ecefb5b27d3946514b696badc552fe2b74271`.
- Bun direct link probe resolved both generation exports successfully, run `20261228T085519395Z-62886-kmmwjh`.

## Static task closure

Restored the owner and seven missing dependencies create-only from g1-m21; updated the existing site-grant from its prior exact hash to the donor, including the producer API and the explicit grant target validation. Direct Bun link check passed for all five static-task runtime exports (run 20261228T090349476Z-82327-0iviz2).

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️static-task/🟦️.ts`: `a5215844b9f13214ec27c720656b5aafe67c7dab0da13698a8ee8d1acf3a47ce`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪪️producer-grant/🟦️.ts`: `17d159759ea2d97f9b97f1f5cf2af5bc04b1ace9e2f6bbe39d3d406ea3378c8e`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/📬️receipts/🟦️.ts`: `f42acaef2170ff8d38ba6e0f7e8664b4b204748c6621c08fdd44e5d210e833ed`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️static-task/🧬️schema/🔣️.json`: `f78c9cb5a874ecdef8aa58d16379d4d3b5abdfee534508570ae80ea944185e4e`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🎫️generation/🟦️.ts`: `969e3d6367eebb9ab6e256a98e3cd1214c2855ef1b67012543193ebfb50f8c02`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪪️producer-grant/🧬️schema/🔣️.json`: `5b42cc11aaa78c8a27fd53f5256d044c881dee88778fe271f15236e1360a7e71`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/📬️receipts/🧬️schema/🔣️.json`: `e71d6dbf3a199cb6a70ae53a4faeac1b7322c1116ffba3fa8dc31f0c89945466`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🎫️generation/🧬️schema/🔣️.json`: `8833da3964845047a284c14031bcaebd0c178340e0c6e4d77b33bbf6c87ad071`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪪️site-grant/🟦️.ts`: `98842b4756301c3d4f0b00a5861913e3881705511b83c2c63b9c124124b1e4fc`

The Flow task file subsequently acquired newer receipt-authority checks while losing its tested prerequisite outcome export. Restored only the authored export seam while preserving those checks. Its focused suite passed 5 tests and 30 assertions (run 20261228T090443337Z-84334-75a93w).

## Flow receipt record

- Restored `🎯️flow-task/📬️receipt/📁️record/🟦️.ts` create-only from g1-m21; donor and live SHA-256 `695e41b32b876d281f3a5091d98ba5fe0e34ec7631c9ba56c1b9b679eff19295`. The static-task importer matched donor SHA-256 `7bd97707c3c5d227359822be47567ff359b65e98516a5207faff1cb52a39a38f`; its sole relative dependency exists.
- Direct Bun import linked all five record exports, run `20261228T092409968Z-30949-p3qj1p`.

## Static dispatch and native browser site

- Restored static-dispatch and the browser-site owner, plan and schema from g1-m21. The dev router matched the donor, and direct static dependencies exist. Owner hashes respectively `fd088ff83582604d500422195b9eb2053de954e24f2b39158b349fa0bff89b98`, `0209d9b7326a460581efbe0aa90d52b8a04d7c19335c283b74e5a49cdd351747`, `a11301313ba62e7745bc1bc6b4350cb65b99e1957e769532a634389014065ec4`, `639379cdc395270609c264d63c218823c3ae40f8ba871f8e685e16784fdc44d6`.
- Reconciled the selection return contract while retaining live descriptor argument validation; restored the additive generation collector roster and subset checks from g1-m21. Added neutral JSON selection cases checked by Ajv, and restored authored generation and plan tests and their JSON fixtures.
- Selector and existing browser birth suites passed 5 tests / 85 assertions. Generation and plan suites passed 6 tests / 44 assertions, including real publications, held artifact groups and renderer roster. Direct Bun imports for native site and static dispatch linked; no build was started.

## Lowpoly Vite common

- Restored `✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🏗️builder/🌐️vite/🧩️common.ts` create-only from g1-m11, SHA-256 `dd4809e2b387d5beb34fc038852aa22297f75f61a7e1ad5f0ee2079637a2eda0`. Live importer and both schema/site inputs matched donor exactly; all relative dependencies exist.
- Light Bun options probe returned `surface`, the authored lowpoly entry and `referencedAssets: true`; run `20261228T093315013Z-62712-091yyt`.

## Lowpoly release config

- Restored the authored lowpoly Vite `📦️release.ts` create-only from g1-m11; SHA-256 `aa57078bc6e36843496938e249d3fa3771d23963a776392f70806fa7eff1ae21`. Both framework release and lowpoly common imports exist.
- Direct Bun import resolved its default function (run `20261228T093444406Z-72201-qr4kl4`).

## Shell input and local-site held source

- Restored shell-input, held-model source and its descriptor companion create-only from g1-m21. SHA-256 values respectively `66b928f84a022775c3d7b6c56310cea899c558438fec605a3f9e2a00bf99f9ca`, `27f7ef0ef5c49aa5719c93cebcb434a9fe17a499c2dec23856374f56e3975cd1`, `9d0030212f20a7112c2c17784aba07de258326611bea225a6f5d1bfaf5837d6c`. Select and static-site producer importers matched donor; newer separate proof owner preserved.
- Direct Bun import linked six shell and four held-model runtime exports (run `20261228T115424361Z-28550-97b282`); no build started.

## Shell-owned template drag

- The m11-era template-drag imported a global PanelGhost bridge but concurrent replication brought in shell-owned callers. The authored m21 template-drag then arrived and matched the live callers and export barrels. Removed the temporary bridge after confirming no live UI/OS importer remained, and restored matching m21 owner-specific test vectors without overwriting newer controller logic.
- Direct Bun behavior probe verified two-owner isolation, stale cancellation and owner-specific cleanup (`20261228T115951915Z-45889-z2eoke`).
- The PanelGhost DOM suite passed all 13 tests using jsdom and the ticket-local PointerEvent setup (`20261228T120047673Z-49084-927zyk`). Bare Bun lacked DOM; an unconfigured Vitest/jsdom run lacked PointerEvent and was not a valid test environment. The repository test router remained queued and was cancelled after the focused DOM run passed.
- Recovered `drag-owners.json` from g1-m21 SHA-256 `ceba22d159e651b037618eaf7d455a26c457aced280c7a5fb387ba73d0d5555b`; the associated test matched donor exactly.
