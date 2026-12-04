/** 📋 Independent Bun glob reference for scoped source pagination. */
import assert from "node:assert/strict";
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {basename, dirname, join} from "node:path";
const fixture=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/🗂️codebase/🧪️tests/🧫️fixtures/path-inventory.json");
const spec=JSON.parse(readFileSync(fixture,"utf8"));
const cwd=mkdtempSync(join(import.meta.dirname,"🗑️generated","paths-"));
const order=(a,b)=>{
    const x=a.split("/"),y=b.split("/");
    for(let i=0;i<Math.min(x.length,y.length);i++){ const diff=Buffer.compare(Buffer.from(x[i]),Buffer.from(y[i]));if(diff)return diff; }
    return x.length-y.length;
};
try {
    for(const name of spec.files){ const p=join(cwd,name);mkdirSync(dirname(p),{recursive:true});writeFileSync(p,""); }
    const ignored=[...spec.ignore,"**/node_modules/**"].map(rule=>new Bun.Glob(rule));
    const files=[...new Bun.Glob("**/*.{ts,tsx,py,cs,go,rs}").scanSync({cwd,onlyFiles:true,followSymlinks:false})]
        .map(p=>p.replaceAll("\\","/")).filter(file=>!ignored.some(glob=>glob.match(file))).sort(order);
    for(const {directory,after,limit,paths} of spec.cases) {
        const selected=files.filter(path=>(!directory||path.startsWith(directory+"/"))&&(!after||order(path,after)>0)).slice(0,limit);
        assert.deepEqual(selected,paths);
    }
    console.log(spec.cases.length,"Bun glob inventory cases passed");
} finally { rmSync(cwd,{recursive:true}); }
