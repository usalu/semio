/** 🧰 Rejects invalid worker request envelopes before dispatching edition commands. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const file=join(directory,"edition-worker.ts");
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const replace=(s:string,before:string,after:string)=>{
  assert.equal(s.split(before).length,2,before);
  return s.replace(before,()=>after);
};

export function applyEditionEnvelopeGuards(source:string){
  source=replace(source,"worker.onmessage = async ({ data }) => {\n",`worker.onmessage = async ({ data }) => {
  if(!data||typeof data!=="object"||Array.isArray(data)||typeof data.kind!=="string"){
    worker.postMessage({kind:"error",message:"ifc.worker.input"});
    return;
  }
`);
  return replace(source,`    } else {
      const file = await editor.export();
      worker.postMessage({ kind: "exported", file });
    }`,`    } else if(data.kind==="export"){
      const file = await editor.export();
      worker.postMessage({ kind: "exported", file });
    }else throw Error("ifc.worker.command");`);
}

const before=readFileSync(file,"utf8");
assert.equal(digest(before),"00a9199424a54e0ce27e4806ea4c4cd25a032f19af7bcebf2c8e164219981eeb");
const after=applyEditionEnvelopeGuards(before);
export const updates=new Map([[file,after]]);
export const plan=[{file:relative(process.cwd(),file).replaceAll("\\","/"),before:digest(before),after:digest(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-worker-envelopes",updates,plan,planFile:"ifc-standalone-r8335-plan.json",
});
