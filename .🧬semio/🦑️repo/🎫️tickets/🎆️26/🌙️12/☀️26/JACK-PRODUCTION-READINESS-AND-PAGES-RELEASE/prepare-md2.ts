import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
const root=join(import.meta.dirname,"🗑️generated"),old=join(root,"md"),next=join(root,"md2"),sha=(b:Uint8Array|string)=>createHash("sha256").update(b).digest("hex");
assert(!existsSync(next));
const manifestBytes=readFileSync(join(old,"stage.json")),stage=JSON.parse(manifestBytes.toString());assert.equal(stage.id,"md");
const edits=new Map([
 ["🧰️framework/🔨️modules/🖼️canvas/🎬️scene/🏷️text/🦀️.rs", ['../../\\u{1f9ea}\\uFE0Ftests/label-hit.json','../../🧪️tests/label-hit.json','a31be71b7d4468c4922807104d02c187189447d453c0430250d8a61054103529']],
 ["🧰️framework/🔨️modules/✍️editor/🔤️text-geometry/🦀️.rs", ['../\\u{1f9ea}\\uFE0Ftests/frame-lines.json','../🧪️tests/frame-lines.json','bbb3113d894d47a0198deaf27a177584a9728fe2d97dc0736e0e690720edb75a']],
]);
const rows:{path:string;before:string;after:string}[]=[];
for(const e of readdirSync(join(old,"tree"),{recursive:true,withFileTypes:true})){
 if(e.isDirectory())continue;assert(e.isFile());const file=join(e.parentPath,e.name),path=relative(join(old,"tree"),file).split(sep).join("/"),before=readFileSync(file),target=join(next,"tree",path);assert(resolve(target).length<=256,target);
 let after=before;if(edits.has(path)){const [from,to,pin]=edits.get(path)!;assert.equal(sha(before),pin,path);const text=before.toString();assert.equal(text.split(from!).length,2,path);after=Buffer.from(text.replace(from!,to!));edits.delete(path)}
 mkdirSync(dirname(target),{recursive:true});writeFileSync(target,after,{flag:"wx"});rows.push({path,before:sha(before),after:sha(after)});
}
assert.equal(edits.size,0);rows.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);assert.equal(rows.length,15);stage.id="md2";stage.title="Correct exact Canvas and editor fixture paths for native tests";
writeFileSync(join(next,"stage.json"),JSON.stringify(stage,null,2)+"\n",{flag:"wx"});
console.log(JSON.stringify({oldManifest:sha(manifestBytes),manifest:sha(readFileSync(join(next,"stage.json"))),inventory:sha(JSON.stringify(rows.map(({path,after})=>[path,after]))),changed:rows.filter(r=>r.before!==r.after)},null,2));
