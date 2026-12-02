import {readCheckpointV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🟦️.ts";
const want=new Set(["files.flags","files.mtime","files.seen","files.bytes"]);
const got:Record<string,Uint8Array>={};
const header=await readCheckpointV1(process.argv[2]!,(name,length)=>{if(!want.has(name))return undefined;return got[name]=new Uint8Array(length);});
const flags=got["files.flags"]!,mtime=new Float64Array(got["files.mtime"]!.buffer),seen=new Float64Array(got["files.seen"]!.buffer);
let live=0,put=0,valid=0,racy=0,zeroMtime=0;
for(let id=0;id<flags.length;id++){const f=flags[id]!;if(!(f&1))continue;live++;if(((f>>1)&3)!==1)continue;put++;if(f&16)valid++;if(!(f&16)||seen[id]!-mtime[id]!<2000)racy++;if(mtime[id]===0)zeroMtime++;}
console.log(JSON.stringify({header,live,put,seenValid:valid,racy,zeroMtime}));
