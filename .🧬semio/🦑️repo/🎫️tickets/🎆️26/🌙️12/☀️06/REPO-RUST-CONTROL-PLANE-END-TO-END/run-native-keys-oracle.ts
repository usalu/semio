import {taskKeysV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧮️derived-nodes/🎯️task-state/🟨️.mjs";
import {writeFileSync} from "node:fs";

const own=(s:string)=>s.padEnd(64,"0").slice(0,64);
const cases:{name:string;order:string[];tasks:Record<string,{own:string|null;dependsOn:string[]}>;forwarded:unknown[]}[]=[
 {name:"single",order:["a:build"],tasks:{"a:build":{own:own("a1"),dependsOn:[]}},forwarded:[]},
 {name:"chain",order:["c:t","b:t","a:t"],tasks:{"a:t":{own:own("a"),dependsOn:["b:t"]},"b:t":{own:own("b"),dependsOn:["c:t"]},"c:t":{own:own("c"),dependsOn:[]}},forwarded:[]},
 {name:"diamond-with-unsorted-dependencies",order:["d:t","c:t","b:t","a:t"],tasks:{"a:t":{own:own("a"),dependsOn:["c:t","b:t"]},"b:t":{own:own("b"),dependsOn:["d:t"]},"c:t":{own:own("c"),dependsOn:["d:t"]},"d:t":{own:own("d"),dependsOn:[]}},forwarded:[]},
 {name:"null-own-poisons-the-dependents",order:["b:t","a:t","z:t"],tasks:{"a:t":{own:own("a"),dependsOn:["b:t"]},"b:t":{own:null,dependsOn:[]},"z:t":{own:own("z"),dependsOn:[]}},forwarded:[]},
 {name:"dependency-outside-the-order-is-ignored",order:["a:t"],tasks:{"a:t":{own:own("a"),dependsOn:["gone:t"]}},forwarded:[]},
 {name:"forwarded-arguments",order:["a:t"],tasks:{"a:t":{own:own("a"),dependsOn:[]}},forwarded:["--x","y z"]},
 {name:"forwarded-objects-sort-their-keys",order:["a:t"],tasks:{"a:t":{own:own("a"),dependsOn:[]}},forwarded:[{b:1,a:{d:2,c:"é \"\\\n"},"\u{1F600}":true,"～":null}]},
 {name:"ids-order-by-utf16-units-not-code-points",order:["～:t","\u{1F600}:t","a:t"],tasks:{"a:t":{own:own("a"),dependsOn:["～:t","\u{1F600}:t"]},"～:t":{own:own("f"),dependsOn:[]},"\u{1F600}:t":{own:own("e"),dependsOn:[]}},forwarded:[]},
];
const rows=[];
for(const c of cases){
 const tasks=new Map(Object.entries(c.tasks).map(([id,t])=>[id,{root:"r",target:id,declaration:{},dependsOn:new Set(t.dependsOn)}]));
 const graph={key:(_k:string,id:string)=>id,getMany:async(ids:string[])=>ids.map(id=>({value:{key:c.tasks[id.slice(2)]!.own}}))};
 const keys=await taskKeysV1({graph,tasks,order:c.order,forwarded:c.forwarded} as never);
 rows.push({...c,keys:Object.fromEntries(keys)});
}
writeFileSync(process.argv[2]!,JSON.stringify({note:"keys come from taskKeysV1 of the TypeScript derived-nodes task state, with the own keys of the task-key nodes given",cases:rows},null,1)+"\n");
