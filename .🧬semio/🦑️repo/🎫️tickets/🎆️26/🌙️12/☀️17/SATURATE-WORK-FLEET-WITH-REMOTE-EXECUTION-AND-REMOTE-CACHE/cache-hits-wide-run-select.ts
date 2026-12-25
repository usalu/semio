/** 🎯️ Selects the test files of a landed stage as the land gate does, without its width cap. */
import {readFileSync,writeFileSync,existsSync} from "node:fs";
import {join,resolve} from "node:path";
import {homedir} from "node:os";

const root=process.cwd(),build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const [stageFolder,out]=process.argv.slice(2);
const stage=JSON.parse(readFileSync(join(stageFolder!,"stage.json"),"utf8"));
const paths:string[]=[...Object.keys(stage.bases),...stage.deletes.filter((path:string)=>!(path in stage.bases))];
const {selectAffectedTestsV1}=await import(join(build,"🔬️test-file/🎯️affected/🟦️.ts"));
const {readTestFileTablesV1,readTestFilePolicyV1}=await import(join(build,"🔬️test-file/🟦️.ts"));
const {landDeclaredTestsV1}=await import(join(build,"🚉️land/🔬️gates/🟦️.ts"));
const policy=readTestFilePolicyV1(),wide={...policy,affected:{...policy.affected,maximumTests:Number.MAX_SAFE_INTEGER}};
const declared:string[]=[...landDeclaredTestsV1(root,{stage,entries:paths.map(path=>({path,op:existsSync(resolve(root,path))?"write":"delete"})),bytes:new Map()})];
const selection=await selectAffectedTestsV1(root,paths,readTestFileTablesV1(root),wide);
const all=[...new Set([...declared,...selection.tests])];
writeFileSync(out!,JSON.stringify({paths,declared,affected:selection.tests,all,rows:selection.rows,vitest:[...selection.vitest.keys()]},null,1));
console.log(paths.length,declared.length,selection.tests.length,all.length);
