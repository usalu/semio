import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};
import {cargoLockFailureContextV1,withCargoLockFailureContextV1} from "../🟦️.ts";

test("lock failure reports bounded local callers without claiming store authority",()=>{
 const oracle=new Database(":memory:");try{for(const row of vectors.cases){const actual=cargoLockFailureContextV1(row.root,row.stack,"refresh");expect(new Ajv().validate(schema,actual)).toBe(true);expect(actual.frames).toEqual(row.frames);expect(actual.phase).toBe("refresh");expect(actual.compilerStore).toBe("unverified");expect((oracle.query("select json_array_length(?) n").get(JSON.stringify(actual.frames)) as {n:number}).n).toBe(row.frames.length);}}finally{oracle.close();}
});

test("a failing owned runner preserves its error and emits only bounded routing facts",async()=>{
 const failure=Error("failure"),seen:unknown[]=[];let actual:unknown;try{await withCargoLockFailureContextV1("/work/project","Error\n    at route (/work/project/src/owner.ts:12:34)","refresh",async()=>{throw failure;},row=>seen.push(row));}catch(error){actual=error;}
 expect(actual).toBe(failure);expect(seen).toEqual([{phase:"refresh",compilerStore:"unverified",frames:["src/owner.ts:12:34"]}]);
});
