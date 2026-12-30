// 🔁️ Second opinion on lock-compare.py: lists for every chain of names from a workspace the exact entry, breadth first, with its own reading of places: bun lock-edges.mjs <old> <new>
import {readFileSync} from "node:fs";

const read=path=>JSON.parse(readFileSync(path,"utf8").replace(/,(?=\s*[}\]])/gu,"")),[before,after]=process.argv.slice(2).map(read);
const tree=lock=>{const root={children:new Map()};for(const [key,entry] of Object.entries(lock.packages)){let at=root;for(const [part] of key.matchAll(/@[^/]+\/[^/]+|[^/]+/gu)){if(!at.children.has(part))at.children.set(part,{children:new Map(),up:at});at=at.children.get(part);}at.entry=entry;}return root;};
const up=(node,name)=>{for(let at=node;at!==undefined;at=at.up){const hit=at.children.get(name);if(hit?.entry!==undefined)return hit;}};
const asks=entry=>{const info=entry.find(value=>value!==null&&typeof value==="object"&&!Array.isArray(value))??{};return ["dependencies","devDependencies","optionalDependencies","peerDependencies"].flatMap(group=>Object.keys(info[group]??{}));};
const A=tree(before),B=tree(after),ids=new Map(),id=node=>{if(!ids.has(node))ids.set(node,ids.size);return ids.get(node);},done=new Set(),queue=[],wrong=new Set();
for(const [path,owner] of Object.entries(after.workspaces)){const place=root=>path===""?root:root.children.get(owner.name)??{children:new Map(),up:root};queue.push([owner.name,place(A),place(B),asks([owner])]);}
let edges=0;
for(let at=0;at<queue.length;at++){const [asker,left,right,names]=queue[at];for(const name of names){edges++;const a=up(left,name),b=up(right,name);if(JSON.stringify(a?.entry)!==JSON.stringify(b?.entry))wrong.add(asker+" asks "+name+": "+a?.entry[0]+" -> "+b?.entry[0]);if(a===undefined||b===undefined||b.entry[0].includes("@workspace:"))continue;const pair=id(a)+" "+id(b);if(!done.has(pair)){done.add(pair);queue.push([b.entry[0],a,b,asks(b.entry)]);}}}
console.log(edges+" edges, "+done.size+" pairs, "+wrong.size+" kinds differ");for(const row of [...wrong].sort())console.log("  "+row);process.exit(wrong.size===0?0:1);
