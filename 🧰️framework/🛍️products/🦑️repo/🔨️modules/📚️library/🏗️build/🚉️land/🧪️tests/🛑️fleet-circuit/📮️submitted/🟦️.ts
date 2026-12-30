import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {landRemoteFleetV1} from "../../../🛰️remote/🟦️.ts";
import {landFleetCircuitV1} from "../../../🛰️remote/🛑️circuit/🟦️.ts";
import {readLandPolicyV1} from "../../../🟦️.ts";

type Answer=Readonly<{kind:string;reason?:string;submitted?:boolean}>;
const text=readFileSync(join(import.meta.dir,"🔣️.json"),"utf8"),vectors=JSON.parse(text) as Readonly<{limits:Readonly<{infrastructureRefusals:number;unsubmittedRefusals:number}>;rows:readonly Readonly<{name:string;answers:readonly Answer[];open:readonly boolean[]}>[]}>;

for(const row of vectors.rows)test(row.name,()=>{
 const circuit=landFleetCircuitV1(vectors.limits);
 expect(row.answers.map(answer=>{circuit.record(answer);return circuit.open();})).toEqual([...row.open]);
});

test("the independent Python model agrees with every row",()=>{
 const run=Bun.spawnSync([testPythonV1()!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:Buffer.from(text)});
 expect(JSON.parse(run.stdout.toString())).toEqual(vectors.rows.map(row=>[...row.open]));
});

const changeset={stage:{version:1,id:"s",lane:"agent",title:"",bases:{},deletes:[]},entries:[],bytes:new Map()} as never;
const ask=async(submitted:boolean)=>{
 const base=readLandPolicyV1(),asked:string[]=[],limits={...base,gates:{...base.gates,fleetCircuit:{infrastructureRefusals:1,unsubmittedRefusals:3},remote:{...base.gates.remote,parallel:1,attempts:1}}};
 const port=landRemoteFleetV1("/nowhere",{},{offload:(async(request:Readonly<{file:string}>)=>{asked.push(request.file);return {kind:"local",reason:"infrastructure",detail:"upload",submitted};}) as never},limits);
 return {answer:await port({gate:{kind:"tests",paths:["a","b","c","d"].map(name=>name+".ts")},changeset,language:"en"}),asked:asked.length};
};

test("the fleet port passes on whether a request left this machine and asks on accordingly",async()=>{
 expect(await ask(false)).toMatchObject({asked:3,answer:{kind:"unavailable",reason:"infrastructure",submitted:false}});
 expect(await ask(true)).toMatchObject({asked:1,answer:{kind:"unavailable",reason:"infrastructure",submitted:true}});
});
