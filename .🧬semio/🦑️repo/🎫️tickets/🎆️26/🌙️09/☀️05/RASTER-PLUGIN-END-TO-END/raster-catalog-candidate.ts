import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {readFile,stat} from "node:fs/promises";
import {basename,isAbsolute,resolve} from "node:path";

const artifactName="semio_hub_raster_component.wasm";
const artifactPath=(value:unknown):string|undefined=>{
 if(typeof value==="string")return isAbsolute(value)&&basename(value)===artifactName?value:undefined;
 if(!value||typeof value!=="object")return;
 for(const child of Object.values(value)){const found=artifactPath(child);if(found)return found;}
};
async function digest(path:string):Promise<string>{
 const hash=createHash("sha256");for await(const chunk of createReadStream(path))hash.update(chunk);return hash.digest("hex");
}
export async function assertRasterCatalogCandidate(capturePath:string,stagedComponent:string):Promise<{sha256:string;bytes:number}>{
 const capture=JSON.parse(await readFile(capturePath,"utf8"));
 assert.equal(capture.exit?.status,0,"candidate Cargo capture must succeed");
 const receipt=await readFile(resolve(capture.receipt.path));
 assert.equal(createHash("sha256").update(receipt).digest("hex"),capture.receipt.sha256,"candidate receipt digest mismatch");
 const parsed=JSON.parse(receipt.toString("utf8"));
 const candidate=artifactPath(parsed.units);
 assert(candidate,"candidate receipt must name its retained Raster component");
 const witnesses=(parsed.units??[]).flatMap((unit:{artifacts?:{path:number;sha256:string}[]})=>unit.artifacts??[])
  .filter((entry:{path:number})=>parsed.strings?.[entry.path]===candidate);
 assert.equal(witnesses.length,1,"candidate requires exactly one compiler artifact digest");
 const [candidateStat,stagedStat,candidateHash,stagedHash]=await Promise.all([stat(candidate),stat(stagedComponent),digest(candidate),digest(stagedComponent)]);
 assert(candidateStat.isFile()&&stagedStat.isFile()&&candidateStat.size>0);
 assert.equal(candidateHash,witnesses[0].sha256,"candidate bytes differ from the captured compiler artifact");
 assert.equal(stagedStat.size,candidateStat.size,"trusted Raster component length differs from candidate");
 assert.equal(stagedHash,candidateHash,"trusted Raster component differs from candidate");
 return {sha256:candidateHash,bytes:candidateStat.size};
}
