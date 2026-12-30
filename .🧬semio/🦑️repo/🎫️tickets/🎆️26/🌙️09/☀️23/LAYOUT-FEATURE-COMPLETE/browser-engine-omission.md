# Browser engine omission linkage

The production bundle in `20261227T051703669Z-38320-s1x5md` reached 2,540 transforms and failed to import `fileURLToPath` from the externalized `node:url` module. The browser WASM bindings import `omittedEngineMessageV1` from engine omission policy. The policy also evaluated the Vite adapter's file paths at module load.

The omission policy now contains only engine inventory, selection, and message logic. The Vite adapter imports that policy and owns Node path conversion and Graph stub routing. The release builder imports the adapter explicitly. Browser use of the policy requires no Node built-ins. The Graph preview's referenced host was absent in the live checkout and locally retained cuts. Its restored status notice follows the shell language and the existing Graph preview tests.

The Rollup regression loads the real browser policy and rejects Node imports. It reproduced `node:url` before the split in `20261227T051900145Z-46852-uuw0y5`. All 11 omission tests passed after the repair in `20261227T052107334Z-57228-aezfdn`, including Graph preview bundling, localized omission, and distribution engine inputs. The full production retry is tracked separately.
