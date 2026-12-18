import {spawnSync} from "node:child_process";
import {snapshotSourcePlanV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🟦️.ts";

const root=process.cwd();
const expected=[
 ["build","snapshot",1],
 ["test","snapshot",0],
 ["test-browser-acceptance",null,0],
] as const;
const independent=spawnSync("/usr/bin/python3",["-I","-c","import json,sys\ntargets=json.load(open(sys.argv[1]))['targets']\nprint(json.dumps([[name,targets[name].get('metadata',{}).get('semio',{}).get('executionSource',{}).get('kind'),len(targets[name].get('outputs',[]))] for name in ('build','test','test-browser-acceptance')]))","/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/📦️packages/🦀️rust/📋️project.json"],{encoding:"utf8"});
if(independent.status!==0)throw Error(independent.stderr);
const resolved=expected.map(([target])=>{
 const source=snapshotSourcePlanV1({root,operation:["run","@semio-tech/cad-cad-rs:"+target],environment:{SEMIO_LANGUAGE:"en"}});
 return [target,source?.kind??null,source?.outputs.length??0];
});
if(JSON.stringify(resolved)!==JSON.stringify(expected)||JSON.stringify(JSON.parse(independent.stdout))!==JSON.stringify(expected))throw Error(JSON.stringify({resolved,expected}));
console.log(JSON.stringify({snapshotDefaults:resolved}));
