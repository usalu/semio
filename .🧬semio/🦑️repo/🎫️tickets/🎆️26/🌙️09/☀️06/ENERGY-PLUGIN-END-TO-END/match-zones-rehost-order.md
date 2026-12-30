# Match Zones split rehost ordering

Both gesture and arrangement reducers now consume the same ordered edit sequence. For an unchanged authored aperture moved onto a newly created child of its former host, the reorder requires the old host, reduced host and aperture to lie in the child plane. It emits child creation, one rehost, then original host reduction. The later duplicate rehost is suppressed. Reverse batch execution restores the old host before rehosting the aperture back, then removes the child. Ineligible/off-plane rehosts keep their original sequence.

The language-neutral fixture `match-zones-rehost.json` and Three.js independent geometry law `match-zones-rehost.test.ts` passed 1 test / 9 assertions in run 20261228T063446901Z-13483-eddftn. The source-native `split_rehost_is_once_between_child_creation_and_host_reduction` law verifies ordering, uniqueness, inverse ordering and off-plane non-reordering; it is authored but unrun because the coordinated native release owns the Cargo queue. Both edited reducer sources parsed without errors in runs 20261228T063503371Z-14152-9aaa98 and 20261228T063503557Z-14153-zvaius. These do not prove Rust compilation, actual mutation replay, browser interaction or release correctness.

An additional source-native law invokes the real `plan::match_zones` on oppositely wound partially coincident walls with an authored window in the retained remainder, and checks that its generated rehost appears exactly once between child creation and reduction of the original host. This Rust law has not been compiled or run. The modified gesture reducer passed the tree-sitter syntax check after adding it (run `20261228T063657047Z-20262-t0obfr`).
## Browser acceptance

The draw scenario now authors a window on a four-metre wall, draws a neighbouring zone that touches the last metre, and invokes Match Zones. It checks that the original window identity refers to a different host and that one undo restores both its original host and the full wall. The scenario passed the TypeScript transpiler in `20261228T063714235Z-21262-46qnv4`. Its live browser execution awaits a packaged candidate.

