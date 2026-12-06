import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import fixture from "./🔣️retained-cut.json" with {type:"json"};

test("declared variants may request an exact retained source digest",()=>{
 const db=new Database(":memory:");try{for(const row of fixture){const digest=row.flag.slice("--source-cut=".length),oracle=db.query("select ?1 in ('generation3d','gis2d') and length(?2)=64 and ?2 not glob '*[^0-9a-f]*' accepted").get(row.variant,digest) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);const request=rootDevPlaygroundRequestV1(["dev","playground",row.variant,"react","prototype",row.flag]);expect(Boolean(request)).toBe(row.accepted);if(request)expect(request.sourceCutDigest).toBe(digest);}}finally{db.close();}
});

import raster from "./🔣️raster-cut.json" with {type:"json"};

test("Raster held cuts match the independent SQLite request law",()=>{
 const db=new Database(":memory:");try{for(const row of raster.cases){const a=row.argv,tail=a.slice(5),flag=tail.at(-1)??"",digest=flag.startsWith("--source-cut=")?flag.slice(13):undefined,emitter=tail[0]==="--published-emitter"?tail[1]:undefined;const oracle=db.query("select ?1 in ('react','wgpu') and ?2='prototype' and (?3='--source-cut' or (substr(?3,1,13)='--source-cut=' and length(substr(?3,14))=64 and substr(?3,14) not glob '*[^0-9a-f]*')) and ?4=0 and (?5=0 or ?1='react') as valid").get(a[3],a[4],flag,Number(tail.includes("--fresh-lane")),Number(emitter!==undefined)) as {valid:number};expect(Boolean(oracle.valid),a.join(" " )).toBe(row.valid);const request=rootDevPlaygroundRequestV1(a);expect(Boolean(request),a.join(" " )).toBe(row.valid);if(request&&digest)expect(request.sourceCutDigest).toBe(digest);}}finally{db.close();}
});
