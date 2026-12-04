# Owned Channel Export Verification

The managed editor and publisher attempts failed with a missing `finishOwnedCommandChannelInputV1` export. The live source now defines it in `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🟦️.ts` and re-exports it through `🎛️owned-execution/🟦️.ts` to `📦️packages/🟦️typescript/🎛️execution/🟦️.ts`. The latter was the reported importer.

A fresh lightweight Bun import of that exact execution package succeeded with exit 0 and verified the exported value is a function. No source modification was needed.

The existing owned channel runtime tests import the execution package: `🎛️owned-execution/📥️capture/📡️channel/🧪️tests/🟦️.ts` exercises real owned-process exchanges against a schema corpus and third-party oracles; `stream.test.ts` tests streaming and invokes the lifecycle suite under an issued parent. Neither currently directly exercises input EOF. The import verification establishes module linkage only; it does not establish Draw startup success.
