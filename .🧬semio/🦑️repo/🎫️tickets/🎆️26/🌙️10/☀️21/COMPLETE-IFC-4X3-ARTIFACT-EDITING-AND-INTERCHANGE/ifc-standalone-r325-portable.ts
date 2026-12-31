/** 📦 Composes the owned earlier-edition ceiling preview over the installed offline shell. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {closureGeometry,closureAdapter} from "./ifc-composite-closure-overlay.ts";
import {part21SelectedSource} from "./ifc-part21-selected-overlay.ts";
import {compositeWorker} from "./ifc-composite-worker-overlay.ts";
import {compositeApp} from "./ifc-earlier-composite-app.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
const prototype=join(root,"🧪️prototype");
const app=join(prototype,"app.ts"),html=join(prototype,"index.html"),build=join(prototype,"build.ts");
const frozen=readFileSync(new URL("./🗑️generated/ifc-standalone-r9997-plan.json",import.meta.url));
assert.equal(digest(frozen),"51142ad1aa929982fc5b250564baed234033312c43f9ad8cc0838fd7158704ec");
assert.equal(digest(readFileSync(new URL("./ifc-earlier-composite-app.ts",import.meta.url))),"9e91ccf711751e82269ead047c2ed222ac7f8367891b9e975564bb7e9b5209f8");
const {files}=JSON.parse(frozen.toString("utf8")) as {files:{file:string;before:string|null;after:string;bytes:number}[]};
assert.equal(files.length,5);
const transforms=new Map([
  [resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🟦️.ts"),closureGeometry],
  [join(prototype,"edition-worker.ts"),compositeWorker],
  [resolve("✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📐️part21/🟦️.ts"),part21SelectedSource],
]);
export const updates=new Map<string,string>();
export const plan=files.map(row=>{
  const file=resolve(row.file);
  const old=existsSync(file)?readFileSync(file,"utf8"):null;
  let next:string;
  if(file===app){
    assert.equal(digest(old!),"d316bb50def40a367b3354667f2f91dded1a47327380aad001b00f0493ab56a3");
    next=compositeApp(old!);
  }else if(file===join(prototype,"ifc-earlier-composite-open.ts")){
    assert.equal(old,null);
    assert.equal(row.before,null);
    next=closureAdapter();
  }else{
    const transform=transforms.get(file);
    assert.ok(old!==null&&transform);
    assert.equal(digest(old),row.before,row.file);
    next=transform(old);
  }
  const after=digest(next),bytes=Buffer.byteLength(next);
  if(file!==app){
    assert.equal(after,row.after,row.file);
    assert.equal(bytes,row.bytes,row.file);
  }
  updates.set(file,next);
  return {...row,before:old===null?null:digest(old),after,bytes};
});
assert.equal(updates.size,files.length);
if(import.meta.main)await standaloneReleaseCommand({
  app,html,build,updates,plan,scope:"ifc-standalone-owned-earlier-ceilings",planFile:"ifc-standalone-r325-plan.json",
});
