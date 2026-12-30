# Deferred packed caller cut audit

Read-only inspection of TypeScript run `20261230T041858034Z-66393-ojnvsz` and source hashes sampled afterward. The run reports that actor-loading and packed deferred import a missing `isPackedDeferredLoadCommand` export; deferred also passes five arguments to the loader's four-argument `load`, leaving its callback implicitly any. Other diagnostics in that run are outside this focused audit.

| Browser bundle relative path | Held SHA-256 | Live SHA-256 | am entry |
| --- | --- | --- | --- |
| `🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts` | `8442bd3a6693627af5f5378ceb159f0fcafec96a8a0542b428e4f77896c2ea66` | `c5cfa07c4d97ffce7dcfab712989ea2affbe2bc7e56800205bd8ca5860a78a2c` | none |
| `📦️distribution/🗜️packed/🔁️deferred/🟦️.ts` | absent | `c154a4c228255e3094f5fd94eb6a753480ae84d3d66a72d8a47a7f3b631a6eaf` | none |
| `📦️distribution/🗜️packed/📥️loader/🟦️.ts` | `221e9ae8bd10312224c78f0e3eb820738956e11cb7668cfe19228e0dd7e7c69c` | `59ea63ad66fddd796b6026839474c7be285f98e039cac6c2ff675fe8cbf8454d` | none |
| `📦️distribution/🗜️packed/📨️protocol/🟦️.ts` | absent | `ad08e8edf7ebe60e5c5fe5ddf52ade249be198356e4c41b9fdc0583238cd9f6c` | none |
| `📦️distribution/🗜️packed/🪟️notice/🟦️.ts` | `b99cc64e05a6fb25547289377b5c900760cb752982135abc5f88227d9473a337` | `7c23477da14f3ff7b5cb9aba80e98c2a2061f7b5bbcc946b325eebe5b22a3521` | none |

The held actor embeds the held legacy loader directly. The live actor imports and serializes `isPackedDeferredLoadCommand`, `loadDeferredPackedCoreV1` and `createPackedCoreLoaderV1`, then chooses the wrapper for deferred recovery with an available scoped channel. The live wrapper owns an operation ID, retry loop, channel and progress forwarding through a fifth loader callback; it expects the missing command validator. The live loader independently owns a scoped channel, operation ID, retry/cancel loop and emits deferred events, with no fifth callback. Adding just an export or argument would not establish a coherent lifecycle: two producers can generate distinct operations and competing notices, and the wrapper is written for a different loader contract.

The held sources and am selection form the older matched actor/loader pair for these paths; the newer live notice, protocol, schema and caller cannot be selectively mixed into that cut. A newer release needs one explicitly selected ownership design across actor, generated worker embedding, loader, notice, protocol/schema and tests, then exact shared source pins and a fresh combined provenance receipt. If retaining the loader-owned design, reconcile the actor's recovery branch and remove or redesign the wrapper as part of the owning implementation; if retaining the wrapper, adapt the loader contract and avoid its independent deferred channel. These are design alternatives for the owner, not a recommendation to overwrite either concurrent change. The serializer uses function source text, so any dependencies of embedded functions must also be present in worker scope.

The sampled sources may have advanced during review. No source was changed, no test or heavy build run, and this analysis does not claim either architecture works.
