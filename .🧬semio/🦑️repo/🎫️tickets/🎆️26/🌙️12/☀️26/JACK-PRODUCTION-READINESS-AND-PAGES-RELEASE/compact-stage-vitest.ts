import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";

const root=process.cwd(),capsule=join(import.meta.dirname,"🗑️generated","pv");
const manifest=JSON.parse(readFileSync(join(capsule,"manifest.json"),"utf8"));
const patch=readFileSync(join(capsule,"candidate.patch"),"utf8");
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
assert.equal(sha(patch),"4f18cb381b5693d7c2d61676d1ecf42525831b1731cbb2253bc845ddc8f35b16");
assert.equal(sha(patch),manifest.patchSha256);
export const entries=new Map<string,string>();
const pieces=patch.split(/(?=^diff --git )/m).filter(Boolean);
assert.equal(pieces.length,manifest.files.length);
for (const [i,piece] of pieces.entries()) {
  const {path,pre,post}=manifest.files[i],file=resolve(root,path);
  assert(piece.startsWith("diff --git a/"+path+" b/"+path+"\n"));
  const lines=piece.split("\n"),index=lines.findIndex(line=>line.startsWith("@@ "));
  const ranges=/^@@ -(\d+),(\d+) \+(\d+),(\d+) @@$/.exec(lines[index]!);
  assert(ranges);
  const old=lines.slice(index+1).filter(line=>line.startsWith("-")).map(line=>line.slice(1));
  const next=lines.slice(index+1).filter(line=>line.startsWith("+")).map(line=>line.slice(1));
  assert.equal(old.length,Number(ranges[2]));
  assert.equal(next.length,Number(ranges[4]));
  const before=pre===null?"":readFileSync(file,"utf8");
  if(pre!==null)assert.equal(sha(before),pre,file);
  const body=before.split("\n"),offset=Number(ranges[1])-(old.length?1:0);
  assert.deepEqual(body.slice(offset,offset+old.length),old);
  body.splice(offset,old.length,...next);
  const after=body.join("\n");
  assert.equal(sha(after),post,file);
  entries.set(file,after);
}
const suite=[...entries.keys()].find(path=>path.endsWith("/🧪️tests/🟦️.ts"));
assert(suite);

export default {
  root,
  plugins:[{
    name:"exact-compact-stage-postimages",
    enforce:"pre",
    resolveId(source:string,importer?:string) {
      const file=isAbsolute(source)?source:importer&&source.startsWith(".")?resolve(dirname(importer),source):undefined;
      return file&&entries.has(file)?file:undefined;
    },
    load(id:string){return entries.get(id);},
  }],
  test:{include:[relative(root,suite)],testTimeout:20_000},
};
