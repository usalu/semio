import assert from "node:assert/strict";
import {mkdtemp, mkdir, readFile, rm, writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const shared=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const overlay=process.argv[2];
const reader=overlay?resolve(overlay,"restore.mjs"):resolve(shared,"🔁️replica/🧷️sidecars/🚑️healer/🩹️held-release/↩️restore/🟨️.mjs");
const {heldRestoreJournalV1}=await import(pathToFileURL(reader).href);
const root=await mkdtemp(join(import.meta.dir,"🗑️generated","reader-"));
const origin="g1-m03",dir=join(root,"v1","origins",origin,"segments"),now=1798363000000;
const canonical="000000000129.jsonl",companion="._"+canonical;
const companionBytes=Buffer.from("0005160700020000000000000000000000000000000000000000","hex");
const line=JSON.stringify({version:1,hlc:now+"-000000-"+origin,path:"src/file.ts",kind:"file",operation:"put",sha256:"a".repeat(64),base:"b".repeat(64),reassert:true})+"\n";
try{
 await mkdir(dir,{recursive:true});
 await writeFile(join(dir,canonical),line);
 await writeFile(join(dir,companion),companionBytes);
 const observed=heldRestoreJournalV1(root,{},now);
 assert.equal(observed.events.length,1,"paired filesystem companion stalled canonical journal reading");
 assert.equal(observed.cursors[origin].segment,canonical);
 assert.deepEqual(await readFile(join(dir,companion)),companionBytes);
 if(overlay){
  const {journalSegmentNumberV1}=await import(pathToFileURL(resolve(overlay,"name.mjs")).href);
  const vectors=JSON.parse(await readFile(join(import.meta.dir,"journal-segment-names-cases.json"),"utf8"));
  for(const [file,segment] of vectors)assert.equal(journalSegmentNumberV1(file)??null,segment,file);
  const saved=heldRestoreJournalV1(root,{[origin]:{segment:companion,offset:0}},now);
  assert.equal(saved.events.length,0);
  assert.deepEqual(saved.cursors,{[origin]:{segment:companion,offset:0}});
  const large="1000000000000.jsonl",previous="999999999999.jsonl";
  await rm(join(dir,canonical));
  await rm(join(dir,companion));
  await writeFile(join(dir,large),line);
  await writeFile(join(dir,previous),line);
  const resumed=heldRestoreJournalV1(root,{[origin]:{segment:large,offset:0}},now);
  assert.equal(resumed.events.length,1);
  assert.equal(resumed.cursors[origin].segment,large);
  const future={segment:"1000000000001.jsonl",offset:0};
  const ahead=heldRestoreJournalV1(root,{[origin]:future},now);
  assert.deepEqual(ahead,{events:[],cursors:{[origin]:future},pending:0});
  await rm(join(dir,large));
  await rm(join(dir,previous));
  await writeFile(join(dir,companion),companionBytes);
  const missing=heldRestoreJournalV1(root,{[origin]:future},now);
  assert.deepEqual(missing,{events:[],cursors:{[origin]:future},pending:0});
 }
 console.log(JSON.stringify({canonicalSidecarSeparation:true,nameFixtureCases:overlay?15:0}));
}finally{await rm(root,{force:true,recursive:true});}
