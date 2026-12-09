// Reads a store written by the native producer with the TypeScript readers: pointer, manifest, fragments, fact index (decode and byte-identical re-encode), member index proof.
// usage: bun graph-custody-oracle.ts <generations-directory>
import {brotliDecompressSync} from "node:zlib";
import {createHash} from "node:crypto";
import {readdirSync,readFileSync,lstatSync} from "node:fs";
import {join} from "node:path";
import {readGenerationPointerV1,readGenerationManifestV1,readGenerationFragmentV1,unpackFactIndexV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/🟨️.mjs";
import {encodeFactIndexV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🧮️fact-codec/🟨️.mjs";
import {parseMemberIndexV1,proveGroupV1,memberKindOfV1,memberStampV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🟨️.mjs";

const directory=process.argv[2],sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex"),report:Record<string,unknown>={};
const pointer=readGenerationPointerV1(readFileSync(join(directory,"current.json")));
const manifestBytes=readFileSync(join(directory,"m",pointer.manifest+".json"));
if(sha(manifestBytes)!==pointer.manifest)throw Error("manifest digest");
const manifest=readGenerationManifestV1(manifestBytes);
if(manifest.generation!==pointer.generation)throw Error("generation");
let fragments=0;
for(const [name,row] of Object.entries(manifest.owners) as [string,any][]){
 const bytes=readFileSync(join(directory,"o",row.fragment+".json.br"));
 if(sha(bytes)!==row.fragment||bytes.length!==row.bytes)throw Error("fragment "+name);
 const fragment=readGenerationFragmentV1(JSON.parse(brotliDecompressSync(bytes).toString("utf8")));
 if(fragment.name!==name||JSON.stringify(fragment.targets)!==JSON.stringify(row.targets))throw Error("fragment content "+name);
 fragments++;
}
const globalBytes=readFileSync(join(directory,"o",manifest.global+".json.br"));
if(sha(globalBytes)!==manifest.global)throw Error("global digest");
const indexBytes=readFileSync(join(directory,"x",manifest.factIndex+".facts.br"));
if(sha(indexBytes)!==manifest.factIndex)throw Error("fact index digest");
const raw=brotliDecompressSync(indexBytes),index=unpackFactIndexV1(indexBytes,1<<28);
const names=Object.keys(manifest.owners);
if(index.owners.length!==names.length||index.owners.some((name:string,at:number)=>name!==names[at]))throw Error("fact index owners");
const again=Buffer.from(encodeFactIndexV1(index,{maximumBytes:1<<28}));
const identical=again.equals(raw);
const text=readFileSync(join(directory,"members.jsonl"),"utf8"),members=parseMemberIndexV1(text,"generations");
const physical:any[]=[];
for(const sub of ["o","x","m"])for(const name of readdirSync(join(directory,sub))){
 const member=sub+"/"+name,kind=memberKindOfV1("generations/"+member),status=lstatSync(join(directory,member),{bigint:true});
 if(!kind)continue;
 physical.push({name:member,kind,bytes:Number(status.size),stamp:memberStampV1(status)});
}
const proof=proveGroupV1(members,physical);
Object.assign(report,{generation:pointer.generation,owners:names.length,fragments,factRows:index.rows.length,factClasses:index.classes.length,factIndexByteIdentical:identical,memberRows:members.rows.size,rejected:members.rejected,leaves:physical.length,proofComplete:proof.complete,stale:proof.stale,unindexed:proof.unindexed});
console.log(JSON.stringify(report));
if(!identical||!proof.complete||members.rejected!==0)process.exit(1);
