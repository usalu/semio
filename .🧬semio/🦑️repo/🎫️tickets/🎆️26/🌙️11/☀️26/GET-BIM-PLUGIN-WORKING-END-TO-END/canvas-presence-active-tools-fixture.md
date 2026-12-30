# Canvas presence active tools fixture

The r44 captured source and live tree both lacked `active-tools.json`, imported by the canvas-presence unit test. The mesh reported the file missing on g1-m02 and g1-m11 and refused disclosure on g1-m03. A fresh fixture now lives under the canvas-presence test fixture taxonomy. Its two cases cover a session and a spawned program, multiple windows and utility tools distinct from the program tool. The test retains its lodash equality oracle and existing generation and sibling-shell assertions.

The focused test failed on the missing import in run `20261227T163149363Z-29852-d2gtnu`. After the fixture and import correction, run `20261227T163228987Z-42742-ukl8x3` passed seven tests with 38 assertions. The already captured r44 source predates the repair.
