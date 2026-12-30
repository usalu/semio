import assert from "node:assert/strict";
import {mkdir,mkdtemp,readFile,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import Ajv from "ajv";
import cases from "./accepted-crash.cases.json" with {type:"json"};
import schema from "./accepted-crash.schema.json" with {type:"json"};
import {scratchAcceptedStore} from "./accepted-reference-store.ts";

const input=resolve(process.argv[2]!),base=resolve(import.meta.dir,"🗑️generated");
if(dirname(dirname(input))!==base||!dirname(input).startsWith(join(base,"accepted-ref-")))throw Error("synthetic scratch input required");
const fixture=JSON.parse(await readFile(input,"utf8"));assert(fixture.synthetic&&!fixture.productionAuthority);assert(new Ajv({strict:false}).compile(schema)(cases));
const root=await mkdtemp(join(base,"accepted-crash-"));
for(const [index] of cases.entries()){const dir=join(root,String(index));await mkdir(dir);scratchAcceptedStore(join(dir,"state.sqlite"),true).close();}
await writeFile(join(root,"input.json"),JSON.stringify({input,synthetic:true}),{flag:"wx"});
console.log(JSON.stringify({root,cases:cases.length,synthetic:true}));
