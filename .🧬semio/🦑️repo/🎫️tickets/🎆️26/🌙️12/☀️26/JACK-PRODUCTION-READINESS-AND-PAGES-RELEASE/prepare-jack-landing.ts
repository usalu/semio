import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, sep } from "node:path";

const ticket = import.meta.dirname, generated = join(ticket,"🗑️generated");
const stage = join(generated,"lr"), tree = join(stage,"tree");
const manifestPath = join(stage,"stage.json");
const hash = (value: Uint8Array) => createHash("sha256").update(value).digest("hex");
const stageDigest = "a939e5d0a358b681621e9890eb66ac2f833099e0d1e40259608be1be79d1cb47";
const prior = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🔨️modules/🧠️lsp/📦️packages/🦀️rust/📜️script.ts";
const priorDigest = "0565fb3ba6b125c2bb0a23604239c46b743b7d771746c286de25ce93eb145f24";
const receipt = join(ticket,"jack-lr-landing-pins.json");
const regular = async (file: string): Promise<Buffer | null> => {
  try {
    assert((await lstat(file)).isFile(),file);
    return await readFile(file);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code==="ENOENT") return null;
    throw error;
  }
};
const manifestBytes = await readFile(manifestPath);
assert.equal(hash(manifestBytes),stageDigest);
const manifest=JSON.parse(manifestBytes.toString("utf8")) as { version:number; id:string; bases:Record<string,string>; deletes:string[] };
assert.equal(manifest.id,"lr");
assert.equal(manifest.deletes.length,5);
const list=(await readdir(tree,{recursive:true,withFileTypes:true}))
 .filter(row=>row.isFile())
 .map(row=>relative(tree,join(row.parentPath,row.name)).split(sep).join("/")).sort();
assert.equal(list.length,78);

const action = process.argv[2] ?? "--plan";
if (action==="--pin") {
  const checkout = process.argv[3];
  assert(checkout && isAbsolute(checkout));
  assert.equal(process.argv.length,4);
  const items = Object.fromEntries(await Promise.all(list.map(async file=>{
    const a=await readFile(join(tree,file)),b=await readFile(join(checkout,file));
    assert(a.equals(b),file);
    return [file,hash(a)];
  })));
  for (const file of manifest.deletes) assert.equal(await regular(join(checkout,file)),null,file);
  await writeFile(receipt,JSON.stringify({ version:1, stageDigest, items },null,2)+"\n",{flag:"wx"});
  console.log("Pinned the exact tested source and deletion inventory.");
  process.exit(0);
}
assert(action==="--plan" || action==="--write");
const pins=JSON.parse(await readFile(receipt,"utf8")) as { version:number; stageDigest:string; items:Record<string,string> };
assert.equal(pins.version,1);
assert.equal(pins.stageDigest,stageDigest);
assert.deepEqual(Object.keys(pins.items).sort(),list);
const writes=new Map<string,Buffer>(), bases=new Map<string,string>(), old=new Map<string,Buffer>(), current=new Map<string,string|null>();
const deletions:string[]=[];
const digestOrNull=(value: Buffer|null)=>value ? hash(value) : null;

const sameBase=(file:string,observed:string|null)=>
  observed===(manifest.bases[file]??null) || (file===prior&&observed===priorDigest);
for(const file of list) {
  const candidate=await readFile(join(tree,file));
  assert.equal(hash(candidate),pins.items[file],file);
  const live=await regular(file), sha=digestOrNull(live);
  current.set(file,sha);
  if (sha===pins.items[file]) continue;
  assert(sameBase(file,sha),"Unrelated source drift: "+file);
  writes.set(file,candidate);
  if(live&&sha){bases.set(file,sha);old.set(sha,live);}
}
for(const file of manifest.deletes) {
  const live=await regular(file),sha=digestOrNull(live);
  current.set(file,sha);
  if(!live||!sha)continue;
  assert.equal(sha,manifest.bases[file],"Unrelated deletion drift: "+file);
  bases.set(file,sha);old.set(sha,live);deletions.push(file);
}
const name=process.argv[3]??"ls";
assert.match(name,/^l[j-z]$/u);
const output=join(generated,name);
const targets=[join(output,"stage.json"),...[...writes.keys()].map(file=>join(output,"tree",file)),...[...old.keys()].map(sha=>join(output,"base",sha))];
assert(targets.every(filename=>filename.length<=256),"A landing stage path exceeds 256 characters");
const verify=async()=>{
  assert.equal(hash(await readFile(manifestPath)),stageDigest);
  for(const [file,sha] of Object.entries(pins.items))assert.equal(hash(await readFile(join(tree,file))),sha,file);
  for(const [file,sha] of current)assert.equal(digestOrNull(await regular(file)),sha,file);
};
await verify();
if(action==="--write"&&name==="ls"){
  const log = await readFile(join(generated,"ls-native-tests.log"),"utf8");
  assert.match(log,/test .*selectable_span_utf8_and_invalid_ranges_are_safe \.\.\. ok/);
  assert.match(log,/test .*utf8_byte_columns_keep_vertical_selection_and_edits_safe \.\.\. ok/);
  assert.match(log,/test .*utf8_label_offsets_share_the_same_boundary_on_every_target \.\.\. ok/);
  assert.match(log,/test .*utf8_offsets_and_tspans_preserve_the_fixture_text \.\.\. ok/);
  assert.match(log,/test result: ok\. [2-9][0-9]* passed; 0 failed/);
}
if(action==="--write"&&writes.size+deletions.length>0){
  await mkdir(output);
  try{
    await mkdir(join(output,"base"));
    for(const [sha,bytes] of old)await writeFile(join(output,"base",sha),bytes,{flag:"wx"});
    for(const [file,bytes] of writes){
      const path=join(output,"tree",file);
      await mkdir(dirname(path),{recursive:true});
      await writeFile(path,bytes,{flag:"wx"});
      assert.equal(hash(await readFile(path)),pins.items[file],file);
    }
    await verify();
    await writeFile(join(output,"stage.json"),JSON.stringify({
      version:1,id:name,lane:"agent",title:"Land the verified Jack language and site release sources",bases:Object.fromEntries(bases),deletes:deletions
    },null,2)+"\n",{flag:"wx"});
  }catch(error){await rm(output,{recursive:true,force:true});throw error;}
}
console.log(JSON.stringify({action,output,writes:writes.size,deletes:deletions.length,alreadyLive:list.length-writes.size,maximum:Math.max(...targets.map(key=>key.length))}));
