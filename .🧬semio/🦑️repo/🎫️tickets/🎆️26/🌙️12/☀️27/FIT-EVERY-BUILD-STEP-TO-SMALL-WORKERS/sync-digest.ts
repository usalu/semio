#!/usr/bin/env bun
/** 🧬️ Lists the live files of the sync service's code digest (`codeDigestV1`), or, with stage folders as arguments, only the files of these stages that are in it, new files counted by the stage's own text left out.
 * @see ../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts */
import {existsSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
const root=process.cwd(),module=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"),support=await import(join(module,"🛡️resilience/🧱️attestation-support/🟦️.ts"));
const own=await support.moduleSourcesV1(module) as readonly string[],all=new Set([...own,...await support.importClosureV1(module,own) as readonly string[]].map(path=>relative(root,resolve(module,path))));
const stages=process.argv.slice(2);
if(stages.length===0)for(const path of [...all].sort())console.log(path);
else for(const stage of stages){
 const file=join(stage,"stage.json");if(!existsSync(file)){console.log(`no stage: ${stage}`);continue;}
 const row=JSON.parse(readFileSync(file,"utf8")) as {bases:Record<string,string|null>;deletes?:readonly string[]},hit=[...Object.keys(row.bases),...row.deletes??[]].filter(path=>all.has(path));
 console.log(`${stage.split("/").pop()}: ${hit.length} of ${Object.keys(row.bases).length} files in the sync digest (${all.size} files)`);for(const path of hit)console.log("  "+path);
}
