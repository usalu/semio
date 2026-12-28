# Extension installation import recovery

The Shooting graph refused the missing installation roster schema. The same installation module also referenced absent metadata and package-manifest schema files; the recovered metadata itself referenced an absent extension-snapshot schema. The following source files were created exclusively from authenticated g1-m11 and verified by SHA-256 after writing (`20261227T141511043Z-73381-rgul56`):

- `🏪️store/📥️installation/🧬️schema/📇️roster/🔣️.json`: `b095421ab159b4bce5d3e02d7f275830ba9f2666c28fc92841cc06cf788ff1f3`.
- `🏪️store/📥️installation/🏷️metadata/🟦️.ts`: `1e5063c95bf6b10f3c39345fae6c5cea86734d1f2e286e403ffdd5fed6be0f2b`.
- `🏪️store/📦️packaging/🧬️schema/🏷️manifest/🔣️.json`: `190897246a84648d6ae04bdf4b9efdb3d5a1fde4eaaf77a9422c26b381298928`.
- `🎠️kernel/🔌️plugin-source/🧬️schema/📦️extension-snapshot.json`: `4128924c901fc8cff10f24553cb356532e93b943279aaa2c996e1f00c3b5a1fb`.

The first three bytes also match g1-m10. g1-m10/m22 have an older extension-snapshot schema lacking the tags and dependencies required by the recovered metadata; g1-m11's schema contains them. Live installation and packaging sources are divergent from the newer peers and were preserved. The live packaging producer's older manifest construction lacks fields required by the recovered manifest schema and the live installation type; it needs separate owner reconciliation before claiming extension package creation works.

The first actual installation import after recovery failed because its existing ZIP owner did not export `MAX_ZIP_BYTES` (`20261227T141520100Z-73652-4156ih`). g1-m11's ZIP owner differed from live only by the `export` keyword. The one-keyword authored change was applied without changing the value or ZIP implementation, after which the actual installation import succeeded (`20261227T141616545Z-76005-8wm833`). Real dependency-pin validation passed three checks (`20261227T141647618Z-77217-pp45dq`). Ajv independently checked six valid/invalid roster, package and extension-snapshot vectors (`20261227T141638696Z-76891-ur4wmi`); its localized-label reference was a deliberately minimal test stub, so this is not a full label-schema validation. No graph or build was launched.
