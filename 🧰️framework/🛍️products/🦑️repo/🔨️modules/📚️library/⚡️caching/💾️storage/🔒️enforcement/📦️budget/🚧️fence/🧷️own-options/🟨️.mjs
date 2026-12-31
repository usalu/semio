import {fileURLToPath,pathToFileURL} from "node:url";

const fence=fileURLToPath(new URL("../🟨️.mjs",import.meta.url));

/** 🧷️ The runtime options the test fence sets in a test process and hands to its Bun and Node children, and nothing beside them; a path with a space cannot stand in `BUN_OPTIONS`. This file only names them, it never loads the fence.
 * @see ../🟨️.mjs `guardLiveStateV1` */
export const FENCE_OPTIONS_V1=Object.freeze({.../\s/u.test(fence)?{}:{BUN_OPTIONS:"--preload="+fence},NODE_OPTIONS:"--import="+pathToFileURL(fence).href});

/** 🔒️ Whether the runtime options of an environment are absent or exactly the ones of the fence: it guards writes and starts and never changes which package a program finds. One character more is a foreign option. */
export const onlyFenceOptionsV1=environment=>["BUN_OPTIONS","NODE_OPTIONS"].every(name=>!environment[name]||environment[name]===FENCE_OPTIONS_V1[name]);
