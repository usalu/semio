import {formatHlcV1,parseHlcV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {readRetirementV1,writeRetirementV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
const [,, origin, mode] = process.argv, store="/Users/Shared/semio-store", by="g1-server", now=Date.now();
const current=await readRetirementV1(store,origin!);
const last=current===undefined?undefined:parseHlcV1(current.hlc);
const hlc=last!==undefined&&last.ms>=now?formatHlcV1({ms:last.ms,counter:last.counter+1},by):formatHlcV1({ms:now,counter:0},by);
const undo=mode==="undo";
await writeRetirementV1(store,{version:1,originId:origin!,by,hlc,wallMs:parseHlcV1(hlc).ms,reason:undo?"":"stale-base-write: old publisher code with a snapshot-jumped, half-applied tree republishes old file contents over newer edits (lane SW); paused until it runs the stale-base guard (publish level 2). Undo: bun sw-retire.ts "+origin+" undo",retired:!undo});
console.log(undo?"undone":"retired",origin);
