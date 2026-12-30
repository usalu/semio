# Courier in observe mode: what it would do with the stuck new files

28 December 2026, 22:35. Nothing was created. Stage `set-courier-stage`; tool: its table script with `rows.json`. The lists of the machines are not complete: the walk over their folders was ended after 25 minutes (m18 about two thirds, m21 and m03 about 60 % of the folders known by then).

| Machine | files | take | known | rival | refused |
|---|---|---|---|---|---|
| g1-m18 | 95 | 74 | 3 | 3 | 15 |
| g1-m21 | 9 | 6 | 2 | 0 | 1 |
| g1-m03 | 188 | 188 | 0 | 0 | 0 |

Checked by hand: 62 files, chosen at random, with separate code (journals, history, ignore rules, live, 17 machines). The courier agrees on 62 of 62.

Not asked in any case: g1-m04 and g1-m13 (silent for days), g1-m09 (never enrolled), g1-m19 (retired).

## Every file

| Machine | Path | sha256 | Courier | Reason | By hand |
|---|---|---|---|---|---|
| m18 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/group-2-diffs/4-service-environment.md` | 33a33e431dd7 | known | known |  |
| m18 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/mcp-servers-before-0415-0515.tsv` | af60c7f8543b | known | known |  |
| m18 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪤️foreign-row/🛑️outdated.test.ts` | 06c0aec9d300 | known | known |  |
| m21 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/compact.json` | be474311c90a | known | known | leave: already published |
| m21 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/compact.test.ts` | b70a7e0b8a58 | known | known | leave: already published |
| m18 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/build/README.md` | 1286860c8660 | refused | not-shared |  |
| m18 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/build/chain.sh` | 6833fb3193e6 | refused | not-shared |  |
| m18 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/build/resume.sh` | e681050db128 | refused | not-shared |  |
| m18 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/build/runner.sh` | 190afb620ca2 | refused | not-shared |  |
| m18 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/build/staged-birth-missing-fields-on-l2n.patch` | e0ae835d6196 | refused | not-shared |  |
| m18 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/build/tests.sh` | 4ce56150605d | refused | not-shared |  |
| m18 | `✏️s/.25a6e4c` | 0aca64cc3e86 | refused | not-shared |  |
| m18 | `✏️s/.8895023` | 106cdbec7d71 | refused | not-shared |  |
| m18 | `✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️harness/📏️tolerance/__pycache__/🐍️.cpython-314.pyc` | ee7b0fd1461e | refused | not-shared |  |
| m18 | `🌎️hub/.257f155` | cc0460aac65e | refused | not-shared |  |
| m18 | `🌎️hub/.6c36d19` | 886e04fc8f8b | refused | not-shared |  |
| m18 | `🌎️hub/.bac719c` | f32dbd85a2c0 | refused | not-shared |  |
| m18 | `🌎️hub/🧩️compositions/🖨️raster/🧩️component/📦️packages/🦀️rust/.🧾️store/component.json` | a6544a83bd9a | refused | not-shared |  |
| m18 | `🎓️teaching/.3d64add` | 9db01bf15017 | refused | not-shared |  |
| m18 | `🎓️teaching/.c1e7372` | 20552903544d | refused | not-shared |  |
| m21 | `🧰️framework/🔨️modules/🖼️canvas/📦️packages/🦀️rust/.🧾️store/stage-runtime-assets.json` | 5f26d35f5da4 | refused | not-shared |  |
| m18 | `✏️s/🧑‍💻dev/🎭️variants/🔋️energy/🌐️site/energy.svg` | 8f85a91e1eec | rival | other version on g1-m11,g1-m15,g1-m20; announced by g1-m18 |  |
| m18 | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧵️canonical-edit/🔏️borrowed-digest/🔣️bulk.json` | 39878d7e96dc | rival | other version on g1-m01; announced by g1-m18 |  |
| m18 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📡️events/🧪️tests/🧫️fixtures/🗄️stale-stage.json` | c6f53ca5bd7b | rival | other version on g1-m01; announced by g1-m18 | ASK: other version m01:16631f |
| m03 | `✏️s/🔌️plugins/🏭️process/⚖️conformance/🟦️.ts` | eecf5ef1d956 | take | new |  |
| m03 | `✏️s/🔌️plugins/📕️norm/🧪️tests/🪪️document-contract/🎲️computed-imports/🔣️.json` | d72f72d22637 | take | new | take |
| m03 | `✏️s/🔌️plugins/🖍️draw/📦️packages/🟦️typescript/🎲️computed-imports/🔣️.json` | 645b5f265e27 | take | new |  |
| m03 | `✏️s/🧑‍💻dev/🏗️fem/🧪️tests/🔬️typescript-package-commands/🎲️computed-imports/🔣️.json` | 8ec871a993e4 | take | new |  |
| m03 | `✏️s/🧑‍💻dev/📋️forms/🧪️tests/🔬️typescript-package-commands/🎲️computed-imports/🔣️.json` | e45429f45581 | take | new |  |
| m03 | `✏️s/🧑‍💻dev/📕️norm/🧪️tests/🔬️typescript-package-commands/🎲️computed-imports/🔣️.json` | b942ac3c2c25 | take | new |  |
| m03 | `✏️s/🧑‍💻dev/🗄️stdio/🧪️tests/📦️artifact-package-graph/🎲️computed-imports/🔣️.json` | c5afd8eaef59 | take | new | take |
| m03 | `✏️s/🧑‍💻dev/🪐️space/🧪️tests/🔬️typescript-package-commands/🎲️computed-imports/🔣️.json` | 10f9c2b025c8 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-mixing-console/🔣️.json` | c956d0ace53b | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-pa-system/🔣️.json` | e8a6645ec6e9 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances/used-turntable-dj-setup/🔣️.json` | 58fab7e4b996 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/reclaimed-balcony-railing/🔣️.json` | 644b31fba54a | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/reclaimed-box-window/🔣️.json` | be8f3ea24baa | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/reclaimed-cast-iron-bathtub/🔣️.json` | 9622ca567ed8 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/reclaimed-zinc-gutter-bundle/🔣️.json` | 573468469d43 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-active-chilled-beam/🔣️.json` | 9a3555310e8a | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-air-cooled-chiller/🔣️.json` | 89045c821505 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-air-handling-unit/🔣️.json` | 0a1155b341af | take | new | take |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-control-cabinet/🔣️.json` | 8de416420304 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-cooling-tower/🔣️.json` | 403434dddd1d | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-refrigerant-cylinders/🔣️.json` | dcecac69e5e9 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-roof-exhaust-fan/🔣️.json` | 83a2a49f89e0 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-solar-collector-pallet/🔣️.json` | 9f229e5ec7bc | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-split-outdoor-unit/🔣️.json` | 201b2a595b86 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-splitter-silencer/🔣️.json` | 21ed0ec7f770 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🧱️components/used-swirl-diffuser-crate/🔣️.json` | 6853d93296ef | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-instrument-flight-cases/🔣️.json` | f41f70d135cd | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-ironing-board/🔣️.json` | a9a43b319ba6 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-kids-bicycle/🔣️.json` | c1737df73bef | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-leaf-collection-cart/🔣️.json` | 300bfe9fba5f | take | new | take |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/used-metronome-and-tuner-kit/🔣️.json` | 512aef0975c0 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🎨️material-paint/🔣️.json` | 981a15d13889 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🏛️drawing-print/🔣️.json` | 621a0db3e360 | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🏛️model-presentation/🔣️.json` | 672691fd1aae | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🏠️house-layout/🔣️.json` | 26275b58266b | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🏠️house-model/🔣️.json` | defdc537a15a | take | new |  |
| m03 | `🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/📍️silhouette-worst-point/🔣️.json` | b6b413030b4d | take | new |  |
| m03 | `🧰️framework/🔨️modules/⚙️runtime/🗣️language/🔢️quantity/🟦️.ts` | 8ed0d3e71a0b | take | new |  |
| m03 | `🧰️framework/🔨️modules/⚙️runtime/🗣️language/🔢️quantity/🦀️.rs` | d42d60121694 | take | new |  |
| m03 | `🧰️framework/🔨️modules/⚙️runtime/🗣️language/🔢️quantity/🧪️tests/🔣️.json` | 4200f1ffaa72 | take | new | take |
| m03 | `🧰️framework/🔨️modules/⚙️runtime/🗣️language/🔢️quantity/🧪️tests/🟦️.ts` | 64d02476995c | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/cancel-tree.json` | 4a289237c64d | take | new | take |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/cancel-tree.rs` | 2f01f8dc7ace | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/cancel-tree.sh` | 6d6af20b0d81 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/cancel-tree.test.ts` | 29d3ced9f355 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📖️texts/🔣️.json` | a8ede7302c04 | take | new | take |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🟦️.ts` | 9b5100ce0696 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🦀️.rs` | d533190bf742 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔑️private-key/🟦️.ts` | 6b27fd100209 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/damaged-reuse.json` | 9696826becc2 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/damaged-reuse.py` | 8ed57be46931 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/damaged-reuse.test.ts` | 7ce48723d8d7 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/short-names.json` | 8dffaf17952b | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/short-names.py` | 48035c7be1ef | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/short-names.test.ts` | 7e3ed7761ece | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/stage-owner.json` | 1862124df2c0 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/stage-owner.test.ts` | 24183ad6e818 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🟦️.ts` | acb2d5109505 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/💿️image-detach/🧪️tests/🕳️foreign-mounts/🐍️.py` | 77ce49d34d15 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/💿️image-detach/🧪️tests/🕳️foreign-mounts/🔣️.json` | 37ac2c3d84c2 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/💿️image-detach/🧪️tests/🕳️foreign-mounts/🟦️.ts` | edb3e26ece92 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔌️providers/🎲️computed-imports/🔣️.json` | f5b41cfd485e | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔒️leases/🧪️tests/⏳️open-patience/🟦️.ts` | 1bb20323c69c | take | new | take |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔒️leases/🧪️tests/🧫️fixtures/⏳️open-patience.json` | f7426328cf8c | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/⚓️boot-anchor/🟨️.d.mts` | 429ddddb1277 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/⚓️boot-anchor/🟨️.mjs` | de74a04585d0 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️test-program/🔣️.json` | 25ddb8cd39e5 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️test-program/🦀️.rs` | 4d209ec130fd | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/recorded-signal.json` | 463e6adb0f28 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/recorded-writer.json` | ee8a3f5fb59b | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/⚓️boot-anchor/🔣️.json` | c49551cbc287 | take | new | take |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/⚓️boot-anchor/🟦️.ts` | b08bdef10d25 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/⚓️boot-anchor/🦀️.rs` | ec401e26e1f4 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/🏷️host-name/🔣️.json` | a0d154f50794 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/🏷️host-name/🟦️.test.ts` | eb4157443f0f | take | new | take |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/🏷️host-name/🦀️.rs` | faac94fcd9d4 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/🧟️zombie-grant/🦀️.rs` | 91be512be479 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/📥️invocation/🎫️suite-birth/🟦️.ts` | 4e8c7fd5f577 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🔒️reinstall-optout/📜️script.ts` | e071172ac96d | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🔒️reinstall-optout/🟦️.ts` | 2e51a2c6baef | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🔒️reinstall-optout/🧪️tests/🐍️.py` | 9dfa4cb57b99 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🔒️reinstall-optout/🧪️tests/🔣️.json` | 3c871a8994fb | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🔒️reinstall-optout/🧪️tests/🟦️.ts` | 7b295f70f9ee | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🟨️bun/🏠️home/📜️script.ts` | 2b5d2643a354 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🟨️bun/🏠️home/🟦️.ts` | 5853288bc9f4 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-scope/🟦️.ts` | 0e5465fae8fa | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🧩️extracted-scope/🧪️tests/🟦️.ts` | b4cfa98dbea7 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🫧️own-process/🟦️.ts` | a7b63a00ea6c | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🎲️computed-imports/🔣️.json` | 0725c8df1c9d | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🧰️tools/🧪️tests/📖️registry/list-labels.json` | 576d64edbc9d | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🤝️ask-first/🦀️.rs` | 64be38deaea9 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🤝️ask-first/🧪️tests/🟦️.ts` | b801bebb4100 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🤝️ask-first/🧪️tests/🦀️.rs` | 1ff106fde9a7 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🧱️job-limit/🍎️darwin/🦀️.rs` | 95980acabf1d | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🧱️job-limit/🐧️cgroup/🦀️.rs` | b11547bb6e5d | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🧱️job-limit/🦀️.rs` | 08e4d3c39a78 | take | new | take |
| m03 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🧱️job-limit/🧪️tests/🔣️.json` | 2fd3e336dd3e | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🧱️job-limit/🧪️tests/🟦️.ts` | d83f7ecbf25c | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🧱️job-limit/🧪️tests/🦀️.rs` | 80a2bc0feecc | take | new |  |
| m03 | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🧱️job-limit/🪟️windows/🦀️.rs` | e6bf300d060a | take | new |  |
| m03 | `🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/📮️deferred/🦀️.rs` | 75207c6e741c | take | new | take |
| m03 | `🧰️framework/🔨️modules/🖱️ui/⌨️tui/🚇️pty/🧪️tests/launch-channel-read.json` | 6a10038c0bc3 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/🧪️tests/scope.json` | cf8a33f37822 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🧊️3d/🗿️model/🧪️tests/🏛️presentation/🟦️.ts` | 6477b67d01bd | take | new |  |
| m03 | `🧰️framework/🔨️modules/🧊️3d/🗿️model/🧫️fixtures/🏛️presentation/🔣️.json` | a21d9e1e9d78 | take | new |  |
| m03 | `🧰️framework/🔨️modules/🧬️schema/✅️validator/🧪️tests/🧩️uniqueness/🔣️.json` | 5618e56579ea | take | new |  |
| m03 | `🧰️framework/🔨️modules/🧬️schema/✅️validator/🧪️tests/🧩️uniqueness/🟦️.ts` | 79c47304de64 | take | new |  |
| m03 | `🧰️framework/🛍️products/📓️print/🧪️tests/🧬️chart-mutations/🎲️computed-imports/🔣️.json` | 02770632bc1a | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📇️commands/🟦️.ts` | 1f6be849c7ac | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📇️commands/🦀️.rs` | a0731113c4bb | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📌️toolchains/🔣️policy.json` | d6dd91c18e89 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📌️toolchains/🦀️.rs` | 08b22fb99945 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🚥️outcome/🔣️.json` | 2052ecbacbf7 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🚥️outcome/🦀️.rs` | 7489d295080a | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/README.md` | 8d07b9a1d370 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🦀️.rs` | 2573e619ad71 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📖️texts/🔣️.json` | e62af028b643 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/README.md` | acf290b57472 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/📋️project.json` | b90b5a78e78e | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile/📜️script.ts` | 5c5bb5b6fa00 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🩹️faults.json` | 2a04546507c7 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/ai-accounts.json` | 27b1e3f9ef1d | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/build-durations.json` | 8bc6ac155134 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/build-health.json` | b46a9370d06c | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/build-phases.json` | 7234c10e5c2e | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/console-action-acknowledgement.json` | 1e3e6933344f | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/console-action-wait.json` | c5956e77b80b | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/console-codebase-server-roster.json` | b2c2c90b5815 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/console-event-fanout.json` | 40eb645700a5 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/console-native-action-outcomes.json` | b4367bc28581 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/console-peer-read-cancellation.json` | d72624a909f4 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/console-peer-read-cancellation.schema.json` | bc6ad9b264d8 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/console-peer-response.json` | 569177f572f3 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/console-peer-response.schema.json` | 5a2ac62d1323 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/console-registered-dev.json` | 6db83c3b50ad | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/host-blocker-read.json` | 8b1aa3a89445 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/host-telemetry.json` | 7b16c8ca672b | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/live-console-sample-series.json` | c3aaf5b63641 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/macos-product-version.json` | 967df3489894 | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧫️fixtures/windows-worker-identity-pipe.json` | 0ace05ae3f53 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets/🧪️tests/🩹️faults.json` | af2790a7bd12 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎯️goals/📖️texts/🔣️.json` | 268e2e145ab6 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎯️goals/🧪️tests/🩹️faults.json` | 84d193af09ee | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🏠️workspace/📖️texts/🔣️.json` | 1fff50fb457f | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🏠️workspace/🧪️tests/🩹️faults.json` | f38153ed5c53 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🛠️developer-tools/🦀️.rs` | bf06ca35d7cb | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📇️tree-index/💾️store/🦀️.rs` | f2049e1ef6b0 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📇️tree-index/🚶️walk/🦀️.rs` | d0b09c3f0319 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📇️tree-index/🦀️.rs` | abb476d57fd6 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📐️model/📖️texts/🔣️.json` | 48f733c961f2 | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📐️model/🧪️tests/🩹️faults.json` | 42fcfcafffc9 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/📏️rules/🦀️.rs` | 2e1f5e8192bf | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🔎️scan/🦀️.rs` | 328c3540816c | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🔮️oracles/🐍️.py` | 8c63c3341351 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📝️todos/📖️texts/🔣️.json` | eb74b348054b | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📝️todos/🧪️tests/🩹️faults.json` | 7a67b65068bf | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📡️events/📖️texts/🔣️.json` | 4ed69827a755 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📡️events/📮️outbox/🦀️.rs` | f5312f2e26a6 | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📡️events/🧪️tests/🩹️faults.json` | 470e142d8e9e | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/📖️texts/🔣️.json` | 5094bee7ca16 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧪️tests/🩹️faults.json` | 724a2b071837 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧬️schema/🪪️entity-resources.json` | bcf1c3528b28 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔎️search/📖️texts/🔣️.json` | f38b9bbbe9a6 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔎️search/🧪️tests/🩹️faults.json` | fbb40e6b7884 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔗️graphql/📖️texts/🔣️.json` | 0d26d0b34490 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔗️graphql/🧪️tests/🩹️faults.json` | 54a3f922d5e6 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🗂️codebase/📖️texts/🔣️.json` | d1ce1db46f76 | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🗂️codebase/🧪️tests/🩹️faults.json` | b187adb43d14 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚚️move/📖️texts/🔣️.json` | 5d6747b99f90 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚚️move/🧐️review/🦀️.rs` | 53eaceea53db | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚚️move/🧪️tests/🩹️faults.json` | 481c5a781d62 | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/📖️texts/🔣️.json` | 7fc387772fda | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🧪️tests/🩹️faults.json` | 5c852b0f82ee | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/↩️returns/🦀️.rs` | 46975a0161b1 | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🧪️booking.json` | 1667e61b14c4 | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🧪️booking.test.ts` | 878da8320b8b | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🧪️deferred.json` | 0757a124856c | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🧪️deferred.py` | 2865bc24cf40 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🧪️deferred.schema.json` | d8b81dc0ad13 | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚶️walk/🦀️.rs` | 9ee1ca61c7d9 | take | new | take |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧑️contributors/📖️texts/🔣️.json` | 8a2d18dc4ea8 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧑️contributors/🧪️tests/🩹️faults.json` | 9dfc19bbc443 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧩️providers/📖️texts/🔣️.json` | 436021817624 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧩️providers/🧪️tests/🩹️faults.json` | 9ac4d31e9778 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📖️texts/🔣️.json` | d06f8b10440d | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🩹️faults.json` | 247d09c26cf3 | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧾️yaml/📖️texts/🔣️.json` | 4cdbbc71fa1a | take | new |  |
| m03 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧾️yaml/🧪️tests/🩹️faults.json` | f81307743b63 | take | new |  |
| m18 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/earlier_property_query.ts` | fe43de6077d2 | take | new |  |
| m18 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit/private_label.ts` | 4d1a8d42edeb | take | new |  |
| m18 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/Cargo.toml` | 854dc312cdb9 | take | new | take needs 1 more new: facts/🥞️psd/📦️packages/🦀️rust/Cargo.toml |
| m18 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/📦️packages/🦀️rust/Cargo.toml` | c5cf237f887f | take | new |  |
| m18 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/📦️packages/🦀️rust/📋️project.json` | 182cc9e9b75b | take | new | take |
| m18 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/📦️packages/🦀️rust/📜️script.ts` | 09ac063b3035 | take | new | take |
| m18 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🦀️.rs` | 6b818af1e924 | take | new |  |
| m18 | `🌎️hub/🧩️compositions/🖨️raster/🧪️tests/🚫️unused-members/🔣️.json` | 3bf2f1771319 | take | new | take |
| m18 | `🌎️hub/🧩️compositions/🖨️raster/🧪️tests/🚫️unused-members/🟦️.test.ts` | 81ecf89b8932 | take | new |  |
| m18 | `🧰️framework/🔨️modules/⏱️trace/🧮️memory/🎚️grant/🧪️tests/screens.test.ts` | a0dc877fc6e6 | take | new |  |
| m18 | `🧰️framework/🔨️modules/⏱️trace/🧮️memory/🎚️grant/🧫️fixtures/🖥️screens.json` | ff7d861a6de7 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📤️publication/🧬️publication-receipt.schema.json` | be2d2e5d8557 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/📦️original-slot/🏗️initialization/🧪️tests/every-field-born.json` | 6b653c43527c | take | new |  |
| m18 | `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/📦️original-slot/🏗️initialization/🧪️tests/every-field-born.test.ts` | f321fb1f7a87 | take | new | take needs 1 more new: ialization/🧪️tests/every-field-born.json |
| m18 | `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🔁️succession/🧪️tests/🐘️cumulative/🟦️.ts` | 25241a495662 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧪️tests/⚰️terminal-first-turn/terminal.test.ts` | 89fa2ae0e977 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧪️tests/📥️command-ingress-pages/🗃️archive.test.ts` | d3e21063519e | take | new |  |
| m18 | `🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧪️tests/🧯️worker-loss/watchdog.json` | d1c9166f431f | take | new |  |
| m18 | `🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧪️tests/🧯️worker-loss/watchdog.test.ts` | 4d26a5cdfac4 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🌫️gaussian/🟦️.ts` | d6f464a2ca41 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🌫️gaussian/🧪️tests/🟦️.ts` | 05db4a94e082 | take | new | take needs 1 more new: work/🔨️modules/🔲️pixels/🌫️gaussian/🟦️.ts |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🧊️cube/🧪️tests/🟦️.ts` | dcb34ca0f93e | take | new | take |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/💧️sample/🧪️tests/🟦️.ts` | 06f4239b7ad1 | take | new | take |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🏃️batch/🧪️tests/png-filters.json` | 3b4f5a890635 | take | new | take |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🏃️batch/🧪️tests/🦀️.rs` | 756efde28c07 | take | new | take |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🕸️webp/📥️decode/🧪️tests/🧫️fixtures/exif.json` | 720f75445074 | take | new | take |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🖌️brush-tip/🟦️.ts` | 5a7e7871f025 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🖌️brush-tip/🧪️tests/🟦️.ts` | da1d7eafcd8b | take | new | take needs 1 more new: ork/🔨️modules/🔲️pixels/🖌️brush-tip/🟦️.ts |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🧪️tests/effect-plan.json` | 1418b6a04c65 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🧪️tests/effect-plan.test.ts` | 91f5b29544b2 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🧪️tests/🥣️kernel/📦️packages/🦀️rust/📋️project.json` | affce778fc45 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🧼️decontaminate/🟦️.ts` | 6a4d79e93655 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🔲️pixels/🧼️decontaminate/🧪️tests/🟦️.ts` | cdf439c7b181 | take | new | take needs 1 more new: 🔨️modules/🔲️pixels/🧼️decontaminate/🟦️.ts |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🔨️modules/⌨️keyboard-areas/🧪️tests/🟦️.ts` | c81cf7625ebb | take | new | take needs 1 more new: odules/⌨️keyboard-areas/🧬️schema/🔣️.json |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🔨️modules/⌨️keyboard-areas/🧬️schema/🔣️.json` | cf7ba883102e | take | new | take |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🛟️chrome-safe-area/🧪️tests/🔣️coalesce.json` | bf6124b35167 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🛟️chrome-safe-area/🧪️tests/🟦️coalesce.test.tsx` | 8181f55ed85a | take | new | take needs 1 more new: chrome-safe-area/🧪️tests/🔣️coalesce.json |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/✏️rename/🔣️focus.json` | 9f7ee6b36dc7 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/✏️rename/🔣️pristine.json` | 8a58c57caf36 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/✏️rename/🟦️focus.tsx` | 2fbe45a24ec1 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/✏️rename/🟦️pristine.tsx` | b88328144969 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/⚓️dock/🧪️tests/navbar-band.json` | 9fb4b977c4cd | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/⚓️dock/🧪️tests/navbar-band.test.tsx` | 4add1a0c3752 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📍️PointPlot/📦️packages/🦀️rust/📋️project.json` | ae727095b04a | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.cases.json` | a89e1f1e8969 | take | new | take |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.test.tsx` | 603e58d7daf3 | take | new | take needs 1 more new: 🧱️elements/📜️Scrollable/focus.cases.json |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/overflow-focus.cases.json` | d28e265c68d7 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/overflow-focus.test.tsx` | 23cb02646c12 | take | new | take |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔝️Navbar/🧪️tests/geometry.json` | b54e8578642d | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔝️Navbar/🧪️tests/geometry.test.tsx` | 2e8967a14916 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/⌨️shortcuts/🔣️.json` | de15e1485fb0 | take | new | take |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/⌨️shortcuts/🟦️.tsx` | a2e321879da5 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/keyboard-open.json` | e1b92f7df313 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/keyboard-open.test.tsx` | b15a11ea5043 | take | new | take needs 1 more new: ments/🖼️Panel/🧪️tests/keyboard-open.json |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/⏱️pane-sync/🟦️.ts` | 67390fee7b92 | take | new | take |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/pane-frame-sync.test.ts` | 6683db67e231 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/pane-mutation.test.ts` | 065c7e9b0307 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/quick-actions-resize.test.tsx` | 425c067e8e74 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/pane-frame-sync.json` | b9b957c328c6 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/pane-mutation.json` | 585a2ec3f2e9 | take | new | take |
| m18 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/quick-actions-resize.json` | bb064cbcf834 | take | new | take |
| m18 | `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🌐️wasm-session/📦️packages/🦀️rust/📋️project.json` | 9b3675429227 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🗺️surface/🎨️paint/👆️auto-pick/📦️packages/🦀️rust/📋️project.json` | 8c367028ca86 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🔍️zoom/📦️packages/🦀️rust/📋️project.json` | cdc6dd5a669c | take | new | take |
| m18 | `🧰️framework/🔨️modules/🛠️tool-machine/🫧️scrub/🧪️tests/reserved-arguments.test.ts` | 8ca8b7f8b8ca | take | new |  |
| m18 | `🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/📦️archive-snapshot.schema.json` | 33d4bb5715ac | take | new |  |
| m18 | `🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/📬️archive-receipt.schema.json` | e98a55aea1e0 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/📬️archive-receipt.test.ts` | 4875d353b4d0 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🧪️tests/📮️post/📋️.json` | 786373feba7f | take | new |  |
| m18 | `🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🧪️tests/📮️post/🟦️.ts` | 93289b797da4 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🧪️tests/🧹️release/🟦️.ts` | 709c3a447edb | take | new |  |
| m18 | `🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🧫️fixtures/release-after-stall.json` | 9de32c747f75 | take | new |  |
| m18 | `🧰️framework/🔨️modules/🧾️app-channel/🧪️tests/📦️archive-copy/typed-archive.json` | aec6b8415e90 | take | new | take |
| m18 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧫️fixtures/🖱️emission-across-document-edit.json` | 4be493f77e95 | take | new |  |
| m21 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📨️UIDialog/🧪️tests/compact.test.ts` | 6d0fb13290c8 | take | new | take |
| m21 | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/🧪️tests/scope.json` | cf8a33f37822 | take | new | take |
| m21 | `🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🧪️tests/source-authority.json` | b6bc07af1c54 | take | new | take |
| m21 | `🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🧪️tests/source-authority.test.ts` | 6b2383209645 | take | new | take needs 1 more new: /🚚️staging/🧪️tests/source-authority.json |
| m21 | `🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🧪️tests/archive.json` | de99ab073d4e | take | new | take |
| m21 | `🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🧪️tests/archive.test.ts` | 80898534dbc3 | take | new | take needs 1 more new: kbone/🧱️worker-wire/🧪️tests/archive.json |
