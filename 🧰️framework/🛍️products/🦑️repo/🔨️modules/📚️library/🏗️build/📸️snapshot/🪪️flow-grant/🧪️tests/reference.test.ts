import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {resolve} from "node:path";
import cases from "./reference.json";
import {snapshotFlowCallerReferenceV1} from "../📥️reference/🟦️.ts";
test("only frozen release site calls carry the separate Flow reference",()=>{
 expect(new Ajv({strict:false}).validate({type:"array",items:{type:"object",required:["site","frozen","mode","holder","accepted"]}},cases)).toBe(true);
 const db=new Database(":memory:"),oracle=db.query("select ?1 and ?2 and ?3='release' and length(?4)=32 and ?4 not glob '*[^0-9a-f]*' as ok");
 try{for(const row of cases){const expected=(oracle.get(Number(row.site),Number(row.frozen),row.mode,row.holder) as {ok:number}).ok===1,root=resolve("snapshot"),origin=row.frozen?resolve("original"):root,selection=["repo","run",row.site?"@semio-tech/framework-os-dev:build-local-site-shooting-react-release":"other"];
  expect(expected).toBe(row.accepted);expect(snapshotFlowCallerReferenceV1(root,origin,selection,row.mode,row.holder)!==undefined).toBe(expected);
 }}finally{db.close()}
});
