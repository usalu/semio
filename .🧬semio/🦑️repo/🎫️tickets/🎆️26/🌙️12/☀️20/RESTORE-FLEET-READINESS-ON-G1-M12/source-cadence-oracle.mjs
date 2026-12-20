import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import {DatabaseSync} from "node:sqlite";
import Ajv from "ajv";
import ts from "typescript";
const base="🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/";
const schema=JSON.parse(readFileSync(base+"🧬️schema/📈️progress.json","utf8")),fixture=JSON.parse(readFileSync(base+"🧪️tests/📈️progress/source-cadence.json","utf8"));
const valid=new Ajv({strict:false}).compile({type:"object",required:["steps","expected"],properties:{steps:{type:"array",minItems:1,items:{type:"object",required:["at","unit","phase"],properties:{at:{type:"number"},unit:{type:"integer"},phase:{enum:["cfg","read","complete"]}}}},expected:{type:"array",items:{type:"integer"}}}});
assert.equal(valid(fixture),true,JSON.stringify(valid.errors));
const source=readFileSync(base+"🟦️.ts","utf8"),tree=ts.createSourceFile("process.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==="createScriptProcessProgressWriterV1");
assert.ok(node);
const text=ts.transpileModule(node.getText(tree)+";return createScriptProcessProgressWriterV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
const make=new Function("progressSchema","formatScriptProcessActivityV1","selectionStageSlotV1","dependencyWorkActivityV1","sourceProviderCounterV1","cacheScanActivityV1","toolingActivityV1",text)(schema,()=>"source",()=>null,()=>null,()=>null,()=>false,()=>null);
let now=0;const writes=[],writer=make(line=>writes.push(line),{LANG:"en"},()=>now);
const db=new DatabaseSync(":memory:"),due=db.prepare("select case when ?1=1 or ?2=1 or ?3 is null or ?4-?3>=?5 then 1 else 0 end as emit"),oracle=[];let last=null;
for(const step of fixture.steps){
 now=step.at;const end=step.phase==="complete",start=step.phase==="cfg"&&step.unit===1;
 if(due.get(Number(start),Number(end),last,now,schema.const.sourceAdmission.minimumPublicationMilliseconds??null).emit){oracle.push(step.unit);last=now;}
 writer.publish({owner:"fixture",command:"compiler",stage:"running",activity:{resource:schema.const.sourceAdmission.resourcePrefix+JSON.stringify({version:1,phase:step.phase,unit:step.unit,units:4,packageName:"pkg",readOperations:0,files:0,bytes:0}),mode:"shared",elapsedMs:now}});
}
writer.flush();db.close();
const actual=writes.filter(line=>line.startsWith("[script] {")).map(line=>JSON.parse(JSON.parse(line.slice(9)).activity.resource.slice(schema.const.sourceAdmission.resourcePrefix.length)).unit);
assert.deepEqual(actual,oracle,"actual writer versus SQLite");
assert.deepEqual(actual,fixture.expected,"expected checkpoints");
console.log("source admission cadence agrees with SQLite");
