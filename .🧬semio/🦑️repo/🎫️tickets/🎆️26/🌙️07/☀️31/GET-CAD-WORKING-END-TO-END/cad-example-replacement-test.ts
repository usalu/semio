import {test} from "bun:test";
import {strict as assert} from "node:assert";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {assertExampleReplacement} from "./cad-example-replacement.ts";
import vectors from "./cad-example-replacement-vectors.json";
import schema from "./cad-example-replacement-vectors.schema.json";

test("example replacement rejects stale or wrong scene and terminal witnesses",()=>{
 assert.ok(new Ajv().validate(schema,vectors));const db=new Database(":memory:");
 for(const row of vectors){
  const base=[{id:"0:shape",position:[0,0,0],rotation:[0,0,0,1],scale:[1,1,1]},{id:"1:slab",position:[0,0,0],rotation:[0,0,0,1],scale:[1,1,1]}],expected=["0:shape","1:slab"],edit={id:"0:new",position:[0,0,0],rotation:[0,0,0,1],scale:[1,1,1]};
  let edited=[...base,edit],after=structuredClone(base),treeAfter=["a","b"],start=1;
  const loads=[{terminal:{operation:1,state:"ready",completed:2,total:2}},{terminal:{operation:2,state:"ready",completed:2,total:2}}];
  if(row.variant==="wrong-example")expected[0]="0:other";
  if(row.variant==="no-edit")edited=[...base];
  if(row.variant==="different-restored-object")after[0]!.id="0:other";
  if(row.variant==="changed-transform")after[0]!.position=[1,0,0];
  if(row.variant==="missing-placement"){base[0]!.position=[];after[0]!.position=[];}
  if(row.variant==="stale-startup")loads.pop();
  if(row.variant==="failed-terminal")loads[1]!.terminal.state="fault";
  if(row.variant==="incomplete")loads[1]!.terminal.completed=1;
  if(row.variant==="wrong-tree")treeAfter=["a","c"];
  const oracle=db.query("select ? = ? as accepted").get(row.variant,"exact") as {accepted:number};assert.equal(Boolean(oracle.accepted),row.accepted,row.id);
  const run=()=>assertExampleReplacement(base,edited,after,expected,["a","b"],treeAfter,loads,start);
  if(row.accepted)assert.equal(run().added,"0:new");else assert.throws(run,undefined,row.id);
 }db.close();
});
