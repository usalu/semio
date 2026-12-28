# Compiler empty-directory module recovery

During canonical source consistency, the bounded live utility/task closure walk `20261228T120412628Z-82427-bb4hvm` found `♻️retire/🔄️rebirth/🧹️empty.ts` missing, imported from sibling `⚙️ports.ts`. Both paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth`.

Authenticated reads from g1-m15, g1-m01 and g1-m02 agreed on the 962-byte module SHA-256 `1f983e095e9e7002558fc64200a268fd3a7d24277f9c52ebbf5d21f195125463` (receipts `20261228T120443012Z-83662-8x8qny`, `20261228T120449403Z-83815-a5oc99`, `20261228T120453675Z-84072-r0bow9`). The caller on m15 and m01 matches live SHA-256 `9efab3b05f4b6c5319f6dca5739c646e6e1ae6597f71a893703178820ecf582e`; m02 has a different caller version. After verifying the live caller and peer digest, restored the exact module with exclusive creation.

Direct import exposed the caller’s expected `removeUnknownEmptyDirectoriesV1` function (`20261228T120536616Z-86138-bph2x1`). A fresh bounded live walk completed 5,393 utility files and 5,268 task files without further missing paths (`20261228T120530000Z-85879-byjsj2`). The walk result is live-source evidence, not proof of the canonical snapshot’s eventual contents. No compiler build was run.
