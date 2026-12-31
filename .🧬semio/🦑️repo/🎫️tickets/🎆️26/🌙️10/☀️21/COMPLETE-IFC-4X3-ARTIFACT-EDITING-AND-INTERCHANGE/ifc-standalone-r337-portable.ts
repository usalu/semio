/** 🛟 Restores exact auth after a cancellable retained worker restarts. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const app=join(directory,"app.ts"),edition=join(directory,"edition.ts");
const hashes=new Map([
  [app,"1fc5a47ef0be6c1b365edc2f1f94750434ff72ea336763cbced9363dbf6d3b67"],
  [edition,"7dd3a1d06cf50fe53fed9c4030224a8cf62e4bac8bf921686cccbdb367885d8c"],
]);
const sha=(text:string|Buffer)=>createHash("sha256").update(text).digest("hex");
function read(file:string){
  const source=readFileSync(file,"utf8");
  assert.equal(sha(source),hashes.get(file),file);
  return source;
}
function replace(source:string,anchor:string,result:string){
  assert.equal(source.split(anchor).length,2,"Depth recovery anchor");
  return source.replace(anchor,()=>result);
}

const appNext=()=>{
  const text=read(app),start=text.indexOf("depthInspect.onclick="),end=text.indexOf("depthApply.onclick=",start);
  assert.ok(start>=0&&end>start);
  let contents=text.slice(start,end);
  contents=replace(contents,"===loaded&&source.session.revision===revision;","===loaded;");
  contents=replace(contents,"if(!fresh())return;const matches=","if(!fresh()||source.session.revision!==result.revision)return;updateControls();const matches=");
  contents=replace(contents,"catch(error){if(fresh()){depthInspectionValue=","catch(error){if(fresh()){updateControls();depthInspectionValue=");
  return text.slice(0,start)+contents+text.slice(end);
};

const editionNext=()=>{
  const text=read(edition);
  let output=replace(text,
    'await this.#resume(owned);if(this.#state!.revision!==revision)throw Error("ifc.depth.stale");const response=await this.#request({kind:"column-depth-inspection",revision,product,requestId},owned);owned.signal?.throwIfAborted();if(this.#state!.revision!==revision||response.kind!=="column-depth-inspection"||response.revision!==revision',
    'if(this.#state?.revision!==revision)throw Error("ifc.depth.stale");await this.#resume(owned);const workerRevision=this.#state!.revision,response=await this.#request({kind:"column-depth-inspection",revision:workerRevision,product,requestId},owned);owned.signal?.throwIfAborted();if(this.#state!.revision!==workerRevision||response.kind!=="column-depth-inspection"||response.revision!==workerRevision');
  output=replace(output,'setColumnDepthStagedAtRevision(revision:string,','setColumnDepthStagedAtRevision(expectedRevision:string,');
  output=replace(output,'this.#edition!=="IFC4"||!revision||edit.kind!=="setColumnDepth"','this.#edition!=="IFC4"||!expectedRevision||edit.kind!=="setColumnDepth"');
  return replace(output,
    'await this.#resume(owned);if(this.#state!.revision!==revision||!fresh())throw Error("ifc.depth.stale");const prepared=await this.#request({kind:"prepare-column-depth",revision,',
    'if(this.#state?.revision!==expectedRevision||!fresh())throw Error("ifc.depth.stale");await this.#resume(owned);if(!fresh())throw Error("ifc.depth.stale");const revision=this.#state!.revision,prepared=await this.#request({kind:"prepare-column-depth",revision,');
};

export const updates=new Map([[app,appNext()],[edition,editionNext()]]);
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:hashes.get(file)!,after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-depth-cancellation-retry",updates,plan,planFile:"ifc-standalone-r337-plan.json",
});
