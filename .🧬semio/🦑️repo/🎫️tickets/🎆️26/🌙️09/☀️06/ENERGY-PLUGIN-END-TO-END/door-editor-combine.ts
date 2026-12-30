import { readFileSync, writeFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { parsePatch, applyPatch, createTwoFilesPatch } from "diff";
const files=["door-ui-draft.patch","door-editor-identity-draft.patch", "door-planner-selection-draft.patch", "door-session-selection-draft.patch","door-bridge-draft.patch","door-gesture-integration-draft.patch","door-arrange-integration-draft.patch", "door-selection-wire-draft.patch", "door-selection-entry-draft.patch", "door-visibility-draft.patch", "door-selection-tests-draft.patch"];
const old=new Map<string,string>(), proposed=new Map<string,string>(), added=new Set<string>();
for(const file of files) for(const patch of parsePatch(readFileSync(new URL(file,import.meta.url),"utf8"))){
 const isNew=patch.oldFileName==="/dev/null",path=(isNew?patch.newFileName!:patch.oldFileName!).replace(/^[ab]\//,"");
 const before=proposed.get(path)??(isNew?"":readFileSync(path,"utf8"));
 if(!old.has(path)){old.set(path,before);if(isNew)added.add(path);}
 const next=applyPatch(before,patch);assert.notEqual(next,false,`${file}: ${path}`);proposed.set(path,next as string);
}
let output="";for(const [path,next] of proposed)output+=createTwoFilesPatch(added.has(path)?"/dev/null":`a/${path}`,`b/${path}`,old.get(path)!,next,"","");
writeFileSync(new URL("door-editor-combined-draft.patch",import.meta.url),output);
console.log(`Combined ${proposed.size} proposed files in memory`);
