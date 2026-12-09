import {neutralBuildTargetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📜️contract/🟦️.ts";
const cases:{id:string;target:Record<string,unknown>}[]=[
 {id:"script",target:{executor:"repo:script",cache:true,options:{command:"repo agents check"},outputs:[],inputs:["sharedGlobals"]}},
 {id:"noop",target:{executor:"repo:noop",cache:false}},
 {id:"bare",target:{}},
 {id:"shorthand",target:{executor:"repo:script",command:"repo x",cache:true}},
 {id:"shorthand-conflict",target:{executor:"repo:script",command:"repo x",options:{command:"repo y"}}},
 {id:"program",target:{executor:"repo:script",options:{program:"node",args:["a.js","b"]}}},
 {id:"program-with-command",target:{executor:"repo:script",options:{program:"node",command:"x"}}},
 {id:"args-not-strings",target:{executor:"repo:script",options:{program:"node",args:[1]}}},
 {id:"unsupported-executor",target:{executor:"nx:run-commands",options:{command:"x"}}},
 {id:"configurations",target:{executor:"repo:script",options:{command:"repo x"},configurations:{ci:{env:{A:"1"}},fast:{command:"repo y"}}}},
 {id:"configuration-env-number",target:{executor:"repo:script",options:{command:"repo x"},configurations:{ci:{env:{A:1}}}}},
 {id:"configuration-fixed-key",target:{executor:"repo:script",options:{command:"repo x"},configurations:{ci:{cache:false}}}},
 {id:"configuration-command-form",target:{executor:"repo:script",options:{program:"node"},configurations:{ci:{command:"x"}}}},
 {id:"configuration-not-object",target:{executor:"repo:script",options:{command:"x"},configurations:{ci:[]}}},
 {id:"dependencies",target:{executor:"repo:script",options:{command:"repo x"},dependsOn:["^build",{target:"test",projects:["a"]}],continuous:true,metadata:{semio:{x:1}}}},
];
const out=cases.map(({id,target})=>{try{return {id,target,expected:neutralBuildTargetV1(structuredClone(target),"p:t")};}catch(error){return {id,target,error:true};}});
await Bun.write(process.argv[2],JSON.stringify(out,null,1)+"\n");
