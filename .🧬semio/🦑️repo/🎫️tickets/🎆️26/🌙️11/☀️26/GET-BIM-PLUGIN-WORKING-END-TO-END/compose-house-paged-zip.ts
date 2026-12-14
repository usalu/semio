import {createHash} from "node:crypto";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),target=join(generated,"house-paged-zip-verified");
const pins=[
 ["zaw-zip-preflight","5d402df027841949114b54e86ea66a1c4e93a6993d19d32f810b213270807841"],
 ["zax-deflate-passes","1648d89e4b37609bde8225cb79ea28b8cc4f66463d942b387cd7630034729da6"],
 ["zay-deflate-source","14eff0ed58a76d31c24fbb69047b4cfb9953bb5e9c2cc5aa41b757be36ce3159"],
 ["zaz-entry-writer","4c5098d695288d81ad49695bc2101a713272943f62651002056c8b194b3c74ac"],
 ["zba-zip-directory","a24e52e713b35bd6c7454c78fc6ccc931550179abfe821f6697fa4490ee26c33"],
 ["zcv-deflate-paged-source","b8f4fc02cf89b084356b6607611954bd6f6cc7e6bb520699d92a519be21dbe45"],
 ["zcw-zip-paged-entry","556dcf0ce364d8dd72db6c8552992450a8969419a13b0c9c468036db0ca4ee70"],
 ["paged-deflate-read-meter","7f9273dd46a08be8c2a843e0c1085c96b5d0a9dbcfad13ec0b074388db42c156"]
];
const hash=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if(!lstatSync(path).isFile())throw Error("Non-regular source "+path);
  const bytes=readFileSync(path);
  if(hash(bytes)!==digest)throw Error("Changed source "+path);
  return bytes;
}
if(existsSync(target))throw Error("Destination exists");
type Row=[string,string,string,string];
const revisions=new Map<string, {live:string, post:string, body:Buffer}>();
let deflateOnly:string|undefined;
for(const [stage,pin] of pins){
  const origin=join(generated,stage);
  const rows:Row[]=JSON.parse(verified(join(origin,"updates.json"),pin).toString());
  for(const [path,live,parent,post] of rows){
    if (!path.startsWith("🧰️framework/🔨️modules/🗜️deflate/") || path.split("/").some(part=>[".","..",""].includes(part)))throw Error("Patch outside Deflate "+path);
    verified(path,live);
    const body=verified(join(origin,"tree",path),post);
    const old=revisions.get(path);
    const current=old?.post??live;
    if(old&&old.live!==live)throw Error("Different live root "+path);
    if(stage==="zcv-deflate-paged-source"&&path.endsWith("/⏳️cursor/🧪️tests/🦀️.rs")){
      const base=verified(join(generated,"zay-deflate-source","tree",path),parent).toString().trimEnd();
      const branch=body.toString().trimEnd();
      if(!branch.startsWith(base)||!old?.body.toString().startsWith(base))throw Error("Deflate test branch changed");
      deflateOnly=branch.slice(base.length).trim();
      if(!deflateOnly.includes("fn paged_two_pass_evidence_and_emission_match_neutral_streams()"))throw Error("Missing paged Deflate regression");
      continue;
    }
    if(current!==parent)throw Error("Different predecessor "+stage+"/"+path);
    if(stage==="zcw-zip-paged-entry"&&path.endsWith("/⏳️cursor/🧪️tests/🦀️.rs")){
      if(!old||!deflateOnly)throw Error("Missing Deflate test branch");
      const expected=old.body.toString().trimEnd()+"\n\n"+deflateOnly;
      const merged=body.toString();
      if(!merged.startsWith(expected)||!merged.slice(expected.length).includes("fn issued_paged_zip_entry_matches_the_canonical_writer_and_closes_on_denial()"))
        throw Error("Combined ZIP test does not preserve both test branches");
    }
    revisions.set(path,{live,post,body});
  }
}
if(revisions.size!==5)throw Error("Unexpected number of Deflate module files");
const pending=mkdtempSync(target+"-");
const rows:Row[]=[];
for(const [path,{live,post,body}] of revisions){
  const file=join(pending,"tree",path);
  mkdirSync(dirname(file),{recursive:true});writeFileSync(file,body);
  rows.push([path,live,live,post]);
}
const manifest=JSON.stringify(rows)+"\n";
writeFileSync(join(pending,"updates.json"),manifest);
renameSync(pending,target);
console.log(JSON.stringify({manifest:hash(manifest),files:rows.length}));
