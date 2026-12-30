import {resolve} from "node:path";
import {localPathsV1,ReplicaBookV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📇️book/🟦️.ts";
import {readCheckpointV1,readWalV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🟦️.ts";

const paths=localPathsV1(resolve(process.argv[2]!)),parts=new Map<string,Uint8Array>(),started=performance.now();
const wanted=/^(queue\.|book\.|origins$|memo:cursors$|files\.(ms|counter|origin)$)/u;
const header=await readCheckpointV1(paths.checkpoint,(name,length)=>{if(!wanted.test(name))return undefined;const bytes=new Uint8Array(length);parts.set(name,bytes);return bytes;});
const read=performance.now();
await readWalV1(paths.wal);
const view=<T>(name:string,type:{new(buffer:ArrayBufferLike):T}):T=>new type(parts.get(name)!.buffer);
const pages:Buffer[]=[],raw=parts.get("book.pages")!,page=1<<20;
console.log(JSON.stringify({readSeconds:(read-started)/1000,rssMegabytes:process.memoryUsage().rss/1048576,paths:header!.paths,queue:header!.queue,pageBytes:raw.length,book:typeof ReplicaBookV1}));
