# Plugin tag export

The live untracked-capable filesystem read found `validPluginTags` exported from `🧰️framework/🔨️modules/🛂️manifest/🏷️plugin-tags/🟦️.ts` and re-exported from the manifest barrel. The implementation accepts arrays whose elements are strings. Direct import via the barrel and valid/invalid values passed in run `20261226T185333816Z-45537-nihalj`; existing plugin tag tests passed 3/3 in `20261226T185302137Z-42313-crw6pc`. No production edits were needed.

The previously failing renderer surface-pick test passed 12/12 in `20261226T185310243Z-43114-uah9rc`; its current import is isolated to the surface module, so this does not independently validate the original manifest import chain. The earlier missing-export result cannot be attributed conclusively to a stale cache or a concurrent edit from the evidence available.

A direct import of the full `World3dHost/🟦️.tsx` entry also passed in run `20261226T185409501Z-48975-tpdni8`.
