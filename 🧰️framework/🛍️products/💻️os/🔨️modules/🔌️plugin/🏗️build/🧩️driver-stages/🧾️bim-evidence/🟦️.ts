import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat,mkdtemp,open,readFile,realpath,rename,rm,writeFile } from "node:fs/promises";
import { isAbsolute,join,relative,sep } from "node:path";
import { compileJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const validate=compileJsonSchemaSubset(schema);
const directory="bim-compiler",recordName="proof.json",provenanceName="cargo.json";
export const BIM_RELEASE_OBSERVATION_BYTES_V1=schema.properties.provenanceBytes.maximum;
type Evidence=Readonly<{
  schema:"semio.bim.native-compiler-evidence/v1";sourceRoot:string;sourceOrigin:string;manifest:string;sourceDigest:string;
  provenanceSha256:string;componentSha256:string;componentReceiptSha256:string;provenanceBytes:number;
}>;
type Capture=Omit<Evidence,"schema"|"provenanceBytes">&Readonly<{provenance:Uint8Array}>;

function paths(value:Evidence):void {
  assert.deepEqual(validate.validate(value),[],"Invalid BIM native compiler evidence");
  const distance=relative(value.sourceRoot,value.manifest);
  assert.ok([value.sourceRoot,value.sourceOrigin,value.manifest].every(isAbsolute)&&distance&&
    distance!==".."&&!distance.startsWith(".."+sep)&&!isAbsolute(distance),"Expected an exact native compiler manifest below its source root");
}

async function physicalDirectory(path:string):Promise<string> {
  const stat=await lstat(path);
  assert.ok(stat.isDirectory()&&await realpath(path)===path,"Expected the physical BIM compiler evidence directory");
  return path;
}

/** 🪪 Selects capture only for an explicitly requested BIM release pass. */
export function bimReleaseEvidenceRequestedV1(flag:string|undefined,mode:string,components:readonly string[]):boolean {
  if(flag===undefined)return false;
  assert.equal(flag,"1","Invalid BIM compiler evidence request");
  return mode==="release"&&components.includes("bim");
}

/** 📤 Stages compiler evidence until the owning component pass completes its custody checks. */
export async function stageBimReleaseEvidenceV1(workspace:string,capture:Capture,signal:AbortSignal) {
  signal.throwIfAborted();
  const {sourceRoot,sourceOrigin,manifest,sourceDigest,provenance,provenanceSha256,componentSha256,componentReceiptSha256}=capture;
  const evidence:Evidence={schema:"semio.bim.native-compiler-evidence/v1",sourceRoot,sourceOrigin,manifest,sourceDigest,
    provenanceSha256,componentSha256,componentReceiptSha256,provenanceBytes:provenance.byteLength};
  paths(evidence);
  assert.equal(createHash("sha256").update(provenance).digest("hex"),provenanceSha256,"Native BIM compiler evidence changed before capture");
  const state=await physicalDirectory(join(workspace,".cache")),temporary=await mkdtemp(join(state,"bim-c-")),output=join(state,directory);
  let live=true;
  const discard=async()=>{if(live){await rm(temporary,{recursive:true,force:true});live=false;}};
  try {
    await writeFile(join(temporary,provenanceName),provenance,{flag:"wx",mode:0o600,signal});
    await writeFile(join(temporary,recordName),JSON.stringify(evidence,null,2)+"\n",{flag:"wx",mode:0o600,signal});
    return {
      async publish() {
        signal.throwIfAborted();
        assert.ok(live,"Compiler evidence staging has already completed");
        await physicalDirectory(state);
        try { await lstat(output); throw Error("The BIM compiler evidence already exists"); }
        catch(error) { if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error; }
        await rename(temporary,output);
        live=false;
      },
      discard,
    };
  } catch(error) {
    await discard();
    throw error;
  }
}

/** 🧾 Verifies the exact bounded provenance bytes exported by the native pass. */
export async function readBimReleaseEvidenceV1(workspace:string,signal:AbortSignal) {
  signal.throwIfAborted();
  const home=await physicalDirectory(join(workspace,".cache",directory)),record=join(home,recordName);
  const info=await lstat(record);
  assert.ok(info.isFile()&&info.size>0&&info.size<=4096,"Expected the BIM compiler evidence receipt");
  const parsed=JSON.parse(await readFile(record,{encoding:"utf8",signal})) as Evidence;
  paths(parsed);
  const provenance=join(home,provenanceName),before=await lstat(provenance,{bigint:true});
  assert.ok(before.isFile()&&before.size===BigInt(parsed.provenanceBytes),"Native BIM compiler evidence size differs");
  const file=await open(provenance,"r"),hash=createHash("sha256");
  try {
    const actual=await file.stat({bigint:true});
    assert.ok(actual.dev===before.dev&&actual.ino===before.ino&&actual.size===before.size,"Native BIM compiler evidence identity changed");
    const buffer=new Uint8Array(64*1024);
    for(let offset=0;offset<parsed.provenanceBytes;){
      signal.throwIfAborted();
      const {bytesRead}=await file.read(buffer,0,Math.min(buffer.length,parsed.provenanceBytes-offset),offset);
      assert.ok(bytesRead>0,"Native BIM compiler evidence was truncated");
      hash.update(buffer.subarray(0,bytesRead));
      offset+=bytesRead;
    }
    const after=await lstat(provenance,{bigint:true});
    assert.ok(after.isFile()&&after.dev===before.dev&&after.ino===before.ino&&after.size===before.size&&after.mtimeNs===before.mtimeNs&&after.ctimeNs===before.ctimeNs,
      "Native BIM compiler evidence changed during read");
    assert.equal(hash.digest("hex"),parsed.provenanceSha256,"Native BIM compiler evidence digest differs");
  } finally { await file.close(); }
  signal.throwIfAborted();
  return {...parsed,provenance};
}
