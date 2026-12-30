/** 🧰 Uses the same exact-source IFC2X3 owner when opening a composite preview. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const file=join(directory,"ifc-earlier-composite-open.ts");
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const before=readFileSync(file,"utf8");
assert.equal(digest(before),"0c7b0344a7982d67410fe907979b4ac1b254e5b26eb48d79f8100dd53c1c371a");
const old="(()=>{const model=decodeIfc2x3(source,decode);return {model,owner:new Ifc2x3NameOwner(model)}})()";
assert.equal(before.split(old).length,2);
assert.equal(before.split("ReturnType<typeof decodeIfc2x3>").length,2);
const after=before.replace(/^import \{decodeIfc2x3\} from "[^\n]+";\n/mu,"")
  .replace(old,"Ifc2x3NameOwner.openSource(source,decode)")
  .replace("ReturnType<typeof decodeIfc2x3>",'ReturnType<typeof Ifc2x3NameOwner.openSource>["model"]');
export const updates=new Map([[file,after]]);
export const plan=[{file:relative(process.cwd(),file).replaceAll("\\","/"),before:digest(before),after:digest(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-composite-material-source",updates,plan,planFile:"ifc-standalone-r8334-plan.json",
});
