import {formatHlcV1,parseHlcV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {readRetirementV1,writeRetirementV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
const [,, origin, mode, force] = process.argv, store="/Users/Shared/semio-store", by="g1-server", now=Date.now();
const current=await readRetirementV1(store,origin!);
const last=current===undefined?undefined:parseHlcV1(current.hlc);
const hlc=last!==undefined&&last.ms>=now?formatHlcV1({ms:last.ms,counter:last.counter+1},by):formatHlcV1({ms:now,counter:0},by);
if(mode==="arm"){
 if(current?.retired!==true){console.error(`refused: ${origin} is not retired`);process.exit(1);}
 if(/^(stale-base-write|probation:)/u.test(current.reason)&&force!=="force"){console.error(`refused: ${origin} was retired for stale puts; the fleet must not lift it by itself, a person or the coordinator lifts it with undo. Pass "force" to arm it anyway.`);process.exit(1);}
 await writeRetirementV1(store,{...current,by,hlc,wallMs:parseHlcV1(hlc).ms,autoLift:true});
 console.log("armed (autoLift; the fleet lifts it when the origin drained, product rule RetirementPolicy)",origin);process.exit(0);
}
if(mode==="probation"){
 await writeRetirementV1(store,{version:1,originId:origin!,by,hlc,wallMs:parseHlcV1(hlc).ms,reason:"",retired:false,probation:{untilMs:now+3_600_000}});
 console.log("probation for one hour (receivers drop a differing put and retire the origin again, product rule ProbationPutCase)",origin);process.exit(0);
}
const undo=mode==="undo";
if(undo&&force!=="force"){
 const attestation=JSON.parse(await Bun.file(`${store}/v1/origins/${origin}/attest.json`).text().catch(()=>"{}")) as {queue?:{incoming?:number};publishCode?:number};
 const incoming=attestation.queue?.incoming;
 if((attestation.publishCode??0)<2||incoming===undefined||incoming>200){console.error(`refused: ${origin} must attest publishCode 2 and an inbound queue of at most 200 paths before its retirement is lifted (incoming=${incoming}, publishCode=${attestation.publishCode}); its unapplied tree would publish old copies as blind puts (lane SWD, 12/11). Pass "force" as the third argument to override.`);process.exit(1);}
}
await writeRetirementV1(store,{version:1,originId:origin!,by,hlc,wallMs:parseHlcV1(hlc).ms,reason:undo?"":"stale-base-write: old publisher code with a snapshot-jumped, half-applied tree republishes old file contents over newer edits (lane SW); paused until it runs the stale-base guard (publish level 2). Undo: bun sw-retire.ts "+origin+" undo",retired:!undo,...undo?{probation:{untilMs:now+3_600_000}}:{}});
console.log(undo?"undone (on probation for one hour)":"retired",origin);
