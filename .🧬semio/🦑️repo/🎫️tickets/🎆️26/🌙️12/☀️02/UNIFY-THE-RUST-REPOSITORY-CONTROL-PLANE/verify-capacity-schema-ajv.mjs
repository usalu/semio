/** 🧪 Compare generated capacity schema closures against the authored root with Ajv. */
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
const root=resolve(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const schema=JSON.parse(readFileSync(join(root,"🧬️schema/🔣️.json"),"utf8"));
const vectors=JSON.parse(readFileSync(join(root,"🧪️tests/🧫️fixtures/🔣️.json"),"utf8"));
const out=process.argv[2];if(!out)throw Error("expected generated schema directory");
const data={Policy:vectors.policy,Host:vectors.cases[0].host,Request:vectors.cases[0].queue[0].request,Plan:{version:1,id:"aaaaaaaa1",jobs:1,cpu:1,memoryMegabytes:64,fixedMegabytes:0,floorMegabytes:0}};
let count=0;const report=[];
for(const name of Object.keys(data)){
 const full=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/"+name});
 const projected=new Ajv({strict:false}).compile(JSON.parse(readFileSync(join(out,name+".json"),"utf8")));
 const source=data[name],cases=[source,null,{},[],{...source,extraField:true}];
 for(const key of Object.keys(source)){const absent={...source};delete absent[key];cases.push(absent,{...source,[key]:null},{...source,[key]:"invalid"},{...source,[key]:-1});}
 let valid=0,invalid=0;
 for(const value of cases){const a=!!full(value),b=!!projected(value);if(a!==b)throw Error(name+" differs for "+JSON.stringify(value));a?valid++:invalid++;count++;}
 if(!full(source)||!valid||!invalid)throw Error(name+" fixture is vacuous");report.push({name,cases:cases.length,valid,invalid});
}
console.log(JSON.stringify({version:1,count,report}));
