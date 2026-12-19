/** 🏠️ Contract: a sealed door works on the checkout the trampoline was started for, not on the checkout that owns the store. A source snapshot lane shares the store (its `.🧬semio` is a link) and runs `repo test-file <relative path>` with the live checkout as the captured root of the snapshot, so a door that took the captured root resolved the lane's files against the live checkout and refused them as outside it.
 * @see ../../🏠️workspace/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {SEALED_WORKSPACE_ROOT_VARIABLE_V1,sealedWorkspaceRootV1} from "../../🏠️workspace/🟦️.ts";

test("the named checkout is taken when it is an existing absolute directory, else the captured root",()=>{
 const directory=mkdtempSync(join(tmpdir(),"sealed-root-"));
 try{
  const name=SEALED_WORKSPACE_ROOT_VARIABLE_V1;
  expect(sealedWorkspaceRootV1("/captured",{[name]:directory})).toBe(directory);
  expect(sealedWorkspaceRootV1("/captured",{})).toBe("/captured");
  expect(sealedWorkspaceRootV1("/captured",{[name]:""})).toBe("/captured");
  expect(sealedWorkspaceRootV1("/captured",{[name]:"relative/lane"})).toBe("/captured");
  expect(sealedWorkspaceRootV1("/captured",{[name]:join(directory,"missing")})).toBe("/captured");
  const link=join(directory,"link");symlinkSync(directory,link);
  expect(sealedWorkspaceRootV1("/captured",{[name]:link}),"a link to a directory is a directory").toBe(link);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the sealed front door resolves against the named checkout and the trampoline names its own root for the door it starts",()=>{
 const entry=readFileSync(new URL("../../🚪️entry/🟦️.ts",import.meta.url),"utf8"),role=readFileSync(new URL("../../../🚪️door/🎭️kernel/🟦️.ts",import.meta.url),"utf8"),trampoline=readFileSync(new URL("../../🚦️trampoline/🚀️launch/🟦️.ts",import.meta.url),"utf8");
 expect(entry.includes("runDoorKernelV1(sealedWorkspaceRootV1(proof.root,process.env),argv,process.env)")).toBe(true);
 expect(role.includes("runBuildDoorMainV1(sealedWorkspaceRootV1(proof.root,process.env),argv,process.env)")).toBe(true);
 expect(trampoline.includes("[SEALED_WORKSPACE_ROOT_VARIABLE_V1]:input.root")).toBe(true);
});
