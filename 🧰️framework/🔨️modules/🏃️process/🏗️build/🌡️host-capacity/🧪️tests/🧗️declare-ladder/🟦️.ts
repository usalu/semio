/** 🧗️ Contract: a request declares its ladder beside its grant: a speculative grant keeps `batch` in its row, the class and the pausable flag go into the `.ladder` sidecar; the Rust gate (`AdmissionReceipt::declared_ladder`) reads the same vectors.
 * @see ./🔣️.json
 * @see ../../🎫️gate/🧪️tests/🦀️.rs */
import {expect,test} from "bun:test";
import type {HostGrantV1} from "../../📏️decision/🟦️.ts";
import {requireHostGrantV1,splitHostGrantLadderV1,type HostGrantLadderV1} from "../../🧗️ladder/🟦️.ts";
import fixture from "./🔣️.json";

type Case=Readonly<{name:string;priority:HostGrantV1["priority"]|"lent";pausable:boolean;rowPriority:HostGrantV1["priority"]|"lent";ladder:HostGrantLadderV1}>;
const classes=["batch","interactive","speculative","lent"] as const;
const record=(value:unknown,what:string):Readonly<Record<string,unknown>>=>{if(typeof value!=="object"||value===null||Array.isArray(value))throw Error(`${what} is not an object`);return value as Readonly<Record<string,unknown>>;};
const readCase=(value:unknown):Case=>{
 const row=record(value,"case"),request=record(row.request,"request"),ladder=record(row.ladder,"ladder"),priority=classes.find(name=>name===request.priority);
 if(typeof row.name!=="string"||priority===undefined||classes.find(name=>name===row.rowPriority)===undefined)throw Error(`case ${String(row.name)} does not name a request class of ${classes.join(", ")}`);
 const pausable=request.pausable;if(pausable!==undefined&&pausable!==true)throw Error(`case ${row.name} has a pausable that is not true`);
 const kept=ladder.priority;if(kept!==undefined&&kept!=="speculative")throw Error(`case ${row.name} has a ladder class that is not speculative`);
 const flag=ladder.pausable;if(flag!==undefined&&flag!==true)throw Error(`case ${row.name} has a ladder pausable that is not true`);
 return Object.freeze({name:row.name,priority,pausable:pausable===true,rowPriority:classes.find(name=>name===row.rowPriority)!,ladder:Object.freeze({...kept===undefined?{}:{priority:kept},...flag===undefined?{}:{pausable:flag}})});
};
const grantOf=(row:Case):HostGrantV1=>requireHostGrantV1({id:"declaredaaaa1",operation:"run",jobs:1,cpu:1,reservedMegabytes:1,admittedAtMs:1,observedMegabytes:null,pid:1,startMs:1,bootAtMs:1,...row.priority==="lent"?{}:{priority:row.priority},...row.pausable?{pausable:true}:{}});

test("the ladder declared by a request equals the shared vectors",()=>{
 for(const row of fixture.cases.map(readCase)){
  const {row:grant,ladder}=splitHostGrantLadderV1(grantOf(row));
  expect(grant.priority??row.priority,row.name).toBe(row.rowPriority);
  expect(ladder??{},row.name).toEqual(row.ladder);
 }
});
