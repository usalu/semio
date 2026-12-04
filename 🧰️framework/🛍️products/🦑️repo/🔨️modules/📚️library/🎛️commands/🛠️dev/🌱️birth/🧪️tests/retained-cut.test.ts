import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import fixture from "./🔣️retained-cut.json" with {type:"json"};

test("only Generation3D may request an exact retained source digest",()=>{
 const db=new Database(":memory:");try{for(const row of fixture){const digest=row.flag.slice("--source-cut=".length),oracle=db.query("select ?1='generation3d' and length(?2)=64 and ?2 not glob '*[^0-9a-f]*' accepted").get(row.variant,digest) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);const request=rootDevPlaygroundRequestV1(["dev","playground",row.variant,"react","prototype",row.flag]);expect(Boolean(request)).toBe(row.accepted);if(request)expect(request.sourceCutDigest).toBe(digest);}}finally{db.close();}
});
