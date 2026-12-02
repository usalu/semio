import {readCheckpointV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🟦️.ts";
import {lstatSync} from "node:fs";
const want=new Set(["files.flags","files.mtime","files.seen","files.bytes","book.starts","book.lengths","book.pages"]);
const got:Record<string,Uint8Array>={};
await readCheckpointV1(process.argv[2]!,(name,length)=>{if(!want.has(name))return undefined;return got[name]=new Uint8Array(length);});
const flags=got["files.flags"]!,mtime=new Float64Array(got["files.mtime"]!.buffer),bytes=new Float64Array(got["files.bytes"]!.buffer),starts=new Float64Array(got["book.starts"]!.buffer),lengths=new Uint16Array(got["book.lengths"]!.buffer),pages=Buffer.from(got["book.pages"]!.buffer);
const root=process.argv[3]!,stride=Number(process.argv[4]??50);
const tally:Record<string,number>={ok:0,gone:0,mtime:0,bytes:0};const samples:string[]=[];let n=0;
for(let id=0;id<flags.length;id+=stride){const f=flags[id]!;if(!(f&1)||((f>>1)&3)!==1)continue;n++;
 const name=pages.subarray(starts[id]!,starts[id]!+lengths[id]!).toString("utf8");
 try{const s=lstatSync(root+"/"+name);if(s.size!==bytes[id])tally.bytes++;else if(s.mtimeMs!==mtime[id]){tally.mtime++;if(samples.length<8)samples.push(`${name} state=${mtime[id]} disk=${s.mtimeMs}`);}else tally.ok++;}catch{tally.gone++;}}
console.log(JSON.stringify({sampled:n,...tally}),samples.join("\n"));
