/** 🧪 Qualifies the future registered material wrapper without editing its live file. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const dir=import.meta.dirname,path=resolve(dir,"ifc2x3-material-replace-regression.test.ts");
const source=readFileSync(path,"utf8"),anchor="contents=guardedTestUpdates().get(file)!";
assert.equal(source.split(anchor).length,2,anchor);
const contents='import {withStalePropertyRegression} from "./ifc2x3-material-stale-regression.ts";\n'+source.replace(anchor,"contents=withStalePropertyRegression(guardedTestUpdates().get(file)!)");
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
await Bun.write(resolve(dir,"🗑️generated/ifc2x3-material-replace-regression-r359.test.ts"),contents);
console.log(JSON.stringify({before:sha(source),after:sha(contents)}));
Bun.plugin({name:"registered-material-regression-candidate",setup(builder){
  builder.onLoad({filter:/ifc2x3-material-replace-regression\.test\.ts$/u},args=>{
    if(args.path===path)return {contents,loader:"ts",resolveDir:dir};
  });
}});
