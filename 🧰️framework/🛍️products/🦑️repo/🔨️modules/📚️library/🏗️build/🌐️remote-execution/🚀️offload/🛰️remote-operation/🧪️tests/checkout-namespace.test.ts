import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./checkout-namespace.json" with {type:"json"};
import {cleanRemoteRootsV1,remoteCleanProtectedNameV1} from "../🧼️clean/🟦️.ts";

test("checkout and generic snapshot namespaces stay under their own owners",async()=>{
 expect(new Ajv().validate(fixture.schema,fixture.cases)).toBe(true);
 using db=new Database(":memory:");
 for(const row of fixture.cases){const oracle=Boolean((db.query("select lower(?) in ('c','s') as protected").get(row.name) as {protected:number}).protected),removed:string[]=[],files={status:()=>({directory:true,symbolicLink:false}),refusal:async()=>undefined,remove:(path:string)=>removed.push(path)};expect(oracle,row.name).toBe(row.protected);expect(remoteCleanProtectedNameV1(row.name),row.name).toBe(oracle);const result=await cleanRemoteRootsV1({base:"/overlay",checkout:"/checkout",stores:[],names:[row.name],files});expect(result.removed.length,row.name).toBe(oracle?0:1);expect(removed.length,row.name).toBe(oracle?0:1);}
});
