/** 📦️ Publishes only bounded, sanitized signed-browser evidence from the owned scratch. */
import {createHash} from "node:crypto";
import {basename,isAbsolute,join,resolve} from "node:path";
import {lstatSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
const digest=value=>createHash("sha256").update(value).digest("hex");
const NAMES=new Set(["signed-original-painted","signed-original-svg","signed-original-png","signed-original-pdf","signed-original-package","signed-original-reopened","document-socket","rectangle-ready","pan-ready","pan-released","rectangle-after-export","pointer-down","pointer-move","pointer-up","created-page-drawing","held-draft","post-release-persisted-batch","exact-committed-witness","svg-one-addition"]);
const safe=(value,depth=0,key="")=>{if(depth>8)return null;if(typeof value==="string"){if(key==="sha256"&&/^[a-f0-9]{64}$/.test(value))return value;if(key==="sourceAddress"&&/^blake3:[a-f0-9]{64}$/.test(value))return value;return {sha256:digest(value)};}if(typeof value==="number")return Number.isFinite(value)?value:null;if(typeof value==="boolean"||value===null)return value;if(Array.isArray(value))return value.slice(0,128).map(row=>safe(row,depth+1));if(typeof value==="object"){const out={};for(const [key,row] of Object.entries(value).slice(0,128))if(/^[a-zA-Z][a-zA-Z0-9_]*$/.test(key))out[key]=safe(row,depth+1,key);return out;}return null;};
const bounded=(path,limit)=>{const stat=lstatSync(path);if(!stat.isFile()||stat.isSymbolicLink()||stat.size>limit)throw Error("Bounded signed evidence file required");return readFileSync(path);};
export function publishSignedLayoutEvidenceV1({root,scratch,kind,sourceDigest,activationSha256,spaceId,documentId}){
 if(!isAbsolute(root)||resolve(root)!==root||!isAbsolute(scratch)||basename(root)!=="signed-layout"||join(root,"original.json").length>256||!["original","pointer"].includes(kind)||![sourceDigest,activationSha256].every(value=>/^[a-f0-9]{64}$/.test(value)))throw Error("Owned signed evidence destination required");
 const parent=lstatSync(join(root,".."));if(!parent.isDirectory()||parent.isSymbolicLink())throw Error("Owned signed evidence parent required");try{mkdirSync(root,{recursive:false});}catch(error){if(error?.code!=="EEXIST")throw error;}const target=lstatSync(root);if(!target.isDirectory()||target.isSymbolicLink())throw Error("Owned signed evidence directory required");
 const report=JSON.parse(bounded(join(scratch,"report.json"),262144).toString("utf8"));if(typeof report.complete!=="boolean"||!Array.isArray(report.steps)||report.steps.length>64)throw Error("Bounded signed evidence report required");
 const steps = report.steps.map(step => {
  if (!step || typeof step !== "object" || typeof step.name !== "string" || !NAMES.has(step.name)) throw Error("Signed evidence step required");
  const {name, ...detail} = step;
  if (name === "exact-committed-witness") {
   const {sha256, count} = detail;
   if (kind !== "pointer" || Object.keys(detail).length !== 2 || typeof sha256 !== "string" || !/^[a-f0-9]{64}$/.test(sha256) || !Number.isSafeInteger(count) || count < 1) {
    throw Error("Exact committed pointer witness required");
   }
  }
  return {name, detail: safe(detail)};
 });
 let canvasSha256;try{const bytes=bounded(join(scratch,"canvas.png"),8388608);if(!bytes.subarray(0,8).equals(Buffer.from([137,80,78,71,13,10,26,10])))throw Error("PNG evidence required");canvasSha256=digest(bytes);writeFileSync(join(root,kind+".png"),bytes,{flag:"wx"});}catch(error){if(error?.code!=="ENOENT")throw error;}
 let canvasSamples;
 if(report.canvasSamples!==undefined){
  if(kind!=="original"||report.canvasSamples!==1||report.complete!==true||!canvasSha256)throw Error("Complete original canvas samples required");
  const names={baseline:"baseline",issuing:"issuing",otherBefore:"other-before",otherAfter:"other-after"},samples={version:1};
  for(const [key,name] of Object.entries(names)){const destination=join(root,"original-"+name+".png");if(destination.length>256)throw Error("Bounded canvas sample path required");const bytes=bounded(join(scratch,name+".png"),8388608);if(!bytes.subarray(0,8).equals(Buffer.from([137,80,78,71,13,10,26,10])))throw Error("PNG canvas sample required");samples[key]=digest(bytes);writeFileSync(destination,bytes,{flag:"wx"});}canvasSamples=samples;
 }
 const scopeSha256=digest(JSON.stringify([spaceId,documentId]));const result={version:1,kind,sourceDigest,activationSha256,scopeSha256,complete:report.complete,steps,...canvasSha256?{canvasSha256}:{},...canvasSamples?{canvasSamples}:{}};writeFileSync(join(root,kind+".json"),JSON.stringify(result)+"\n",{flag:"wx"});return result;
}
