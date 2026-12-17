import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import Ajv2020 from "ajv/dist/2020.js";

type Outcome="committed"|"cancelled"|"partial"|"fault"|"unknown";
type Owner={actor:string;instance:number;window:string;operation:string;generation:string};
type Event=readonly [string,Outcome?];
const schema=JSON.parse(await readFile(new URL("./cancellation-disposition.schema.json",import.meta.url),"utf8"));
const fixture=JSON.parse(await readFile(new URL("./cancellation-disposition.fixture.json",import.meta.url),"utf8")) as {owner:Owner;cases:Array<{id:string;events:Event[];outcome:Outcome|null}>};
const valid=new Ajv2020({strict:true}).compile(schema);
const same=(a:Owner,b:Owner)=>a.actor===b.actor&&a.instance===b.instance&&a.window===b.window&&a.operation===b.operation&&a.generation===b.generation;
function model(owner:Owner,events:Event[]):Outcome|null {
  let terminal:Outcome|null=null,ack=false,conflict=false,result:Outcome|null=null;
  for(const [kind,value] of events){
    if(kind==="request")continue;
    if(kind==="terminal"||kind==="foreign-terminal"){
      const identity=kind==="foreign-terminal"?{...owner,generation:"0000000000000008"}:owner;
      if(!same(owner,identity)||!value||!valid({...identity,disposition:value}))continue;
      if(terminal!==null&&terminal!==value)conflict=true;else terminal=value;
    }else if(kind==="ack"&&terminal!==null&&!conflict)ack=true;
    else if(kind==="completion"&&terminal!==null&&ack&&!conflict&&result===null)result=terminal;
  }
  return result;
}
test("explicit original terminal disposition requires matching identity, ACK and completion",()=>{
  for(const row of fixture.cases)expect(model(fixture.owner,row.events),row.id).toBe(row.outcome);
});
test("schema refuses missing, invented, malformed and unbounded terminal identities",()=>{
  const base={...fixture.owner,disposition:"cancelled"};expect(valid(base)).toBe(true);
  for(const bad of [{...base,disposition:"requested"},{...base,generation:"7"},{...base,actor:""},{...base,window:"x".repeat(257)},{...base,extra:true}])expect(valid(bad)).toBe(false);
});
