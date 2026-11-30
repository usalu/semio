// H309: the Rust scope and plan the gate computes for the H287 bundle on the existing overlay. usage: bun scope.ts <overlay>
import {readFileSync} from "node:fs";
import {posix,join} from "node:path";
import {createHash} from "node:crypto";
import {rustScopeOfV1} from "../H304/proof/rc/🚦️gate/🟦️.ts";
import {rustPlanV1,rustArgumentsV1} from "../H304/proof/rc/🟦️.ts";
const overlay=process.argv[2]!,checkout="/Users/ueli/Documents/semio";
const bundle=JSON.parse(readFileSync(join(import.meta.dir,"../H304/proof-h287/bundle.json"),"utf8")) as {files:Record<string,string>};
const bytes=new Map<string,Uint8Array>(),entries=Object.entries(bundle.files).map(([path,text])=>{bytes.set(path,new TextEncoder().encode(text));return {path,op:"write" as const};});
const seen=rustScopeOfV1({root:checkout,overlay,entries,bytes});
console.log(JSON.stringify({mode:seen.scope.mode,touched:seen.scope.touched.length,dependents:seen.scope.dependents.length,unverified:seen.scope.unverified}));
const groups=rustPlanV1(seen.graph,seen.scope,undefined);
for(const [at,group] of groups.entries()){const touched=group.crates.filter(c=>seen.scope.touched.includes(c));console.log(JSON.stringify({at,workspace:group.workspace,crates:group.crates.length,touched:touched.length,names:touched.slice(0,6)}));}
