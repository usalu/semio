import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,relative,sep} from "node:path";
import {appFile,panelFile,localeDraftSource,localePanelSource} from "./ifc-locale-draft-overlay.ts";

const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
export const prototype=dirname(appFile);
export const updates=new Map<string,string>();
const sources=[
  [appFile,"09f0ba3a3ab8b7f740707789cf879b0c1b73f8b894877625f462ffd730eedf47","955bd39e238200b8676519505efbef65ca46b70a91617e55349fac24c10a43e7",localeDraftSource],
  [panelFile,"b2f468acd81479fe33705bef88849403ff4b22ce24dae971820ab7ee08a211db","67e862549a2b31774d9d9f9f9b4585734893ce7cee02b2336910b64dfbd75f71",localePanelSource],
] as const;
export const plan=sources.map(([path,before,after,transform])=>{
  const original=readFileSync(path,"utf8");
  assert.equal(digest(original),before,path);
  const updated=transform(original);
  assert.equal(digest(updated),after,path);
  updates.set(path,updated);
  return {file:relative(process.cwd(),path).split(sep).join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
if(import.meta.main) {
  const receipt=JSON.stringify({version:1,scope:"ifc-standalone-locale-drafts",files:plan},null,2)+"\n";
  await Bun.write(process.argv[2]!,receipt);
  console.log(digest(receipt));
}
