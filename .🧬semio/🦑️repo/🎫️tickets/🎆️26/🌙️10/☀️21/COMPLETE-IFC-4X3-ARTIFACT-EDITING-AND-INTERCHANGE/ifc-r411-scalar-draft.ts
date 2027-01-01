/** 📐 Binds earlier-IFC scalar draft recovery and the worker channel to one source cut. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {relative,resolve} from "node:path";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
import {planar} from "./ifc-r410-snapshot-transfer-progress.ts";

export {planar};
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const inputs=[
 {name:"earlier-property-panel.ts",before:"dd0b4ac7a91cf2a1bdad116a438287a4b5193579c7e9e9cea13b515ef9361135",after:"fe39c6d9805c9317ca778ee88ef58109a69935e4b2f7e9cfe859e8ab0958e899",saved:"r411-panel-before"},
 {name:"edition-worker.ts",before:"3b388cb896b0f2ef1ea6a59880eae5e3538c3273c70e9ad6fc5c27617262f1a4",after:"f3eff0d9945d5b5bcf185049359d0ff4892d8fc676016e22c1aac2b39233660f",saved:"r411-worker-before"},
 {name:"edition-worker-channel.ts",before:null,after:"3960d438d999671b61f53108757e3dfa68c221dc3abd9cf198c01ea46d80f714",saved:null},
] as const;
const hash=(data:string|Uint8Array)=>createHash("sha256").update(data).digest("hex");

/** 🧬 Reads the ordinary source owned by the qualified candidate. */
export async function readScalarDraftUpdates(){
 return new Map(await Promise.all(inputs.map(async input=>{
  const file=resolve(root,input.name),text=await Bun.file(file).text();
  assert.equal(hash(text),input.after,input.name);
  return [file,text] as const;
 })));
}

/** 🪪 Recovers exact source bytes from before this publication. */
export async function readScalarDraftPrevious(file:string){
 const input=inputs.find(row=>resolve(root,row.name)===resolve(file));
 assert.ok(input,file);
 if(!input.saved)return;
 const bytes=new Uint8Array(await Bun.file(resolve(import.meta.dirname,"🗑️generated",input.saved)).arrayBuffer());
 assert.equal(hash(bytes),input.before,input.name);
 return bytes;
}

if(import.meta.main){
 const updates=await readScalarDraftUpdates();
 await standaloneReleaseCommand({app:resolve(root,"app.ts"),html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-scalar-draft-recheck",updates,plan:inputs.map(({name,before,after})=>{
   const file=resolve(root,name);
   return {file:relative(process.cwd(),file),before,after,bytes:Buffer.byteLength(updates.get(file)!)};
  }),planFile:"ifc-standalone-r411-plan.json"});
}
