# Packed notice missing protocol audit

The combined test `20261230T040007344Z-77271-8ifqi4` fails at module loading because live `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts` imports `../📨️protocol/🟦️.ts`, which is absent. The path is absent in both live and held `~/.l/3f08/c/11ee309f406c`, and am has no entries under packed distribution, so its overlay neither adds the module nor replaces the held notice. The held candidate notice itself predates the new import and does not have deferred UI. The test ran against live, not proof that the held candidate has the same import failure.

| File relative to packed | Live SHA-256 | Held SHA-256 |
| --- | --- | --- |
| `📥️loader/🟦️.ts` | `221e9ae8bd10312224c78f0e3eb820738956e11cb7668cfe19228e0dd7e7c69c` | `221e9ae8bd10312224c78f0e3eb820738956e11cb7668cfe19228e0dd7e7c69c` |
| `🟦️.ts` | `e426bc8cdf39f6e694fed5a92083033c36d7bf73faf7ce21867f0b82eb130489` | `e426bc8cdf39f6e694fed5a92083033c36d7bf73faf7ce21867f0b82eb130489` |
| `🧪️tests/🔣️.json` | `07b4e8944073aea2966de3cf4b6de34367432ff9177f018ee40f4f745f3e4e86` | `07b4e8944073aea2966de3cf4b6de34367432ff9177f018ee40f4f745f3e4e86` |
| `🧪️tests/🟦️.ts` | `02f49a5bcabd60460f14adbaab5ec7ef8e437261ad777cbc0865da540719156d` | `02f49a5bcabd60460f14adbaab5ec7ef8e437261ad777cbc0865da540719156d` |
| `🧬️schema/🔣️.json` | `850abc0d760c0b1bac588b519112298a248e4d32c8ef24e345788edf0cf52f0d` | `87b4d520d29821cdc05e7847e0d89b069b360434bbe4cc9f77bb8d1b2b5f4e7b` |
| `🪟️notice/📖️texts/🔣️.json` | `35a7100e57c8242c3700169bc1a9384c3bd571dfaceeb76b1825e9af1c5fceee` | `6c8dab74eaad4e0b677e625f348309cc2dfe99b034e5173c7a291729cbab2160` |
| `🪟️notice/🟦️.ts` | `4bd8ab7b9804f505687e7f30247364d591ff68e0151a9f582e518302d9205370` | `b99cc64e05a6fb25547289377b5c900760cb752982135abc5f88227d9473a337` |
| `📨️protocol/🟦️.ts` | absent | absent |

Live schema adds `PackedDeferredLoadEvent` and `PackedDeferredLoadCommand`, and live notice adds scoped per-operation progress, retry/cancel, revision filtering and focus behavior. The live loader is byte-identical to held and currently emits the existing `load` event and handles `cancel`; no deferred producer was found in the browser-bundle source scan. The existing packed tests import notice but exercise legacy load progress. The schema defines strict event and command shapes, including safe integer attempts/revisions and conditional error code rules. A runtime guard that merely checks `kind` would not satisfy that schema.

Exact-path checks found no matching metadata in the 2,633 locally enumerated lost records, no entry in local generated stage manifests, and no file at the checked local snapshot roots. Git HEAD has no such path and its reachable HEAD history showed no entry; the tracked-deleted query under packed was empty. An all-refs history search failed on an unrelated corrupt remote ref, so other historical refs and external custody remain unproven. No original bytes were recovered.

The minimum safe focused repair for the current live integration is to obtain or author the schema-consistent protocol module with types and a strict untrusted-event validator, plus positive and malformed/ordering cases against the schema and the existing notice behavior. Recheck the whole deferred producer/command lifecycle before claiming functional retry/cancel: satisfying the import alone only unblocks loading, while this loader still emits legacy events. Preserve the live notice, schema and translations; replacing them with held versions would discard concurrent work. If the goal is solely a frozen-cut build, retain the exact older notice and source identity, rather than silently mixing current files. Reconcile reviewed bases and pin any later combined cut before build.

Read-only inspection; no build, stage or live file was changed.
