import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./native-gis-cancel-reason.json" with {type:"json"};
import schema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧬️cancel-diagnostic.json" with {type:"json"};
import {publishCargoArtifactCancellationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics/🛑️cancellation/🟦️.ts";
import {nativeGisCancelReason} from "./native-gis-cancel-reason.mjs";
test("Cargo cancellation projects only authored categories",()=>{const db=new Database(":memory:"),validate=new Ajv({strict:false}).compile(schema);try{for(const row of fixture){const value=row.resource.slice(schema.resourcePrefix.length),oracle=(db.query("select case when substr(?1,1,length(?2))=?2 and exists(select 1 from json_each(?3) where value=?4) then ?4 else null end result").get(row.resource,schema.resourcePrefix,JSON.stringify(schema.enum),value) as {result:string|null}).result;expect(oracle).toBe(row.expected);if(oracle!==null)expect(validate(oracle)).toBe(true);expect(nativeGisCancelReason(schema.framePrefix+JSON.stringify({event:schema.event,reason:value}))).toBe(oracle);}expect(nativeGisCancelReason(schema.framePrefix+"not-json")).toBeNull();expect(nativeGisCancelReason(schema.framePrefix+JSON.stringify({event:schema.event,reason:"deadline",extra:"secret"}))).toBeNull();}finally{db.close();}});

test("the Cargo owner publishes each bounded category without altering failure flow",()=>{for(const reason of schema.enum){const rows:unknown[]=[];publishCargoArtifactCancellationV1((row:string)=>rows.push(row),reason);expect(rows).toEqual([schema.framePrefix+JSON.stringify({event:schema.event,reason})+"\n"]);}expect(()=>publishCargoArtifactCancellationV1(()=>{throw Error("closed");},"deadline")).not.toThrow();});
