# OS and Play import audit

Managed light Bun scan `20261228T025345310Z-19819-e608jc` used the repository's `relativeSpecifiersOfSourceV1` and Bun resolution on 4,950 JS/TS files under the complete OS and Play roots, excluding node_modules and dist. It reported three unresolved references at that live-tree instant:

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts` imports `../../🤝️peer-edits/🟦️.ts`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🚪️artifact-open/🟦️.ts` imports `../🤝️peer-edits/🟦️.ts`. Both point to the same absent worker peer-edits module and are ordinary static imports.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/📦️packages/🦀️rust/🟦️.ts` exports from `../../🕸️bindings/flow_core.js`; the bindings folder held only package.json. This appears to be generated build output, not established missing authored source; its prerequisite remains to be verified by the owner.

An earlier scan during concurrent recovery found the local-site module absent; the root worker subsequently restored it, and the later scan included it. A narrower regex scan also found references embedded in test fixture strings and generated worker source; these are not established static source imports. This audit is a live-tree resolution check, not a plan, build, source-cut or package-availability verification.
## Browser storage source restored

Authenticated reads on g1-m08 and g1-m14 agreed on the newer peer-edit owner, both live-caller revisions and its two tests. The older peer-edit owner on g1-m07 still used a different call signature. Its two caller files already matched the newer revisions on g1-m08 and g1-m14 in `20261228T025452143Z-23486-utwrsn`. The exact newer group was restored together in `20261228T025542914Z-26199-rijxj4` after checking the previous live hashes at both existing destinations. The peer helper now supplies covered IDs to the folder acknowledgement owner so folder and Hub custody can be accounted for separately. The two peer tests passed in `20261228T025618516Z-27780-pr0cel`, both normal worker entry modules loaded in `20261228T025631470Z-28341-ml45rm`, and the 10 browser-folder tests passed in `20261228T025631517Z-28342-9qj3fp`.

Flow's browser publication explicitly rewrites the source import of the generated binding to the managed package's `../flow_core.js`. No source placeholder or generated binding was copied into the checkout. [Flow publication source](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🟦️.ts)

## Authored Energy distribution scope

The consolidated import scan checked 5,859 OS, shared UI and Play files and found no missing authored relative imports in `20261228T030253907Z-47081-e41v9n`. The Flow package's generated binding is reported separately by its exact canonical destination. [Preflight script](release-imports.ts)

BEM Energy now declares Surface, Editor and Graph as its optional engine set in the site configuration. The managed graph selection and Vite input selection use the same declaration. The focused test failed on the previous undeclared roster in `20261228T030428356Z-51806-7qyez6`; both Energy site tests, including the independent SQLite roster comparison, passed in `20261228T031046720Z-68843-hdmhde`. The omitted Flow and Puzzle engines have no current Energy site session factories. The actual release bytes and browser performance remain to be measured.

The existing weather route evidence now checks the owner descriptor's actual EPW activation event and current native assembly instead of a removed handwritten topic constructor. Its managed run passed in `20261228T031048086Z-68842-6hypdf`, confirming the authored release closure and deferred EPW activation. Browser import and annual simulation after a released EPW upload still require the real candidate. The broader OS distribution unit run exposed a separate Graph omission inconsistency in other scoped preview variants and is being investigated.

## Browser peer edit ledger

The restored browser worker rebuilt and scanned all pending peer edit IDs for every new message. It now keeps an ordered membership set, adds only newly received IDs and removes only acknowledged IDs. Archive coverage still copies the IDs visible at capture so edits arriving during encoding or persistence stay pending. The neutral fixture reproduced a full pending-ledger iteration in `20261228T032339539Z-3124-ij9tik`. The fixed implementation matched the independent SQLite ordering and uniqueness result, and all 23 peer, folder durability and browser-folder tests passed in `20261228T032435127Z-5199-j096nf`. The durability fixture also proved the worker sends the storage notice after the exact folder write succeeds.

In a local Bun microbenchmark of 3,000 small batches with duplicate IDs, the previous array update took 74.27 ms median and the new update took 0.057 ms across five samples. Both produced the same ordered ledger. The measurements isolate ID bookkeeping and do not measure browser edit or save latency (`20261228T032457153Z-5962-tripkj`).

The wider test run exposed fixture interference because two suites used the same user and document IDs (`20261228T032647604Z-10148-sj94to`). The large-operation suite passed by itself; giving its fixture a distinct document ID and always closing its simulated tab let all 26 lifecycle, outbox, attachment and close-preparation tests pass together in `20261228T032754286Z-14106-71a58b`.
