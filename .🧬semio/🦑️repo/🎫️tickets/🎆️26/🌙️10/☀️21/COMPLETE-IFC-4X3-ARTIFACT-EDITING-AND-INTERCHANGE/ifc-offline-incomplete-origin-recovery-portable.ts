/** 🛟 Shows editor recovery instructions when the verified shell and origin are unavailable. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const file=join(directory,"offline-shell-worker.ts");
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const before=readFileSync(file,"utf8");
assert.equal(digest(before),"2913558ee88d0ba81dd47ad74ba89223c6af1459d8c247862124f480849c1cb6");
const old="  if(!response)return Response.error();\n  if(exact)event.waitUntil";
assert.equal(before.split(old).length,2);
const after=before.replace(old,`  if(!response||response.status>=500){
    discard(response);
    return unavailablePage();
  }
  if(exact)event.waitUntil`);
export const updates=new Map([[file,after]]);
export const plan=[{file:relative(process.cwd(),file).replaceAll("\\","/"),before:digest(before),after:digest(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-incomplete-origin-recovery",updates,plan,planFile:"ifc-standalone-r8333-plan.json",
});
