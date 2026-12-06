import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import fixture from "./gis-linked-cut.json" with {type:"json"};
test("a private s browser can bind GIS demand to the Hub's exact retained digest",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const suffix=row.flag==="scoped"?"gis@"+fixture.digest:row.flag==="unscoped"?fixture.digest:"gis@bad";
  const request=rootDevPlaygroundRequestV1(["dev","playground",row.variant,row.renderer,row.mode,"--source-cut="+suffix]);
  const valid=Boolean(db.query("select ?='s' and ?='prototype' and ?='react' and substr(?,1,4)='gis@' and length(?)=68").values(row.variant,row.mode,row.renderer,suffix,suffix)[0]![0]);
  expect(valid).toBe(row.accept);expect(Boolean(request)).toBe(valid);if(request){expect(request.sourceCutComponent).toBe("gis");expect(request.sourceCutDigest).toBe(fixture.digest);}
 }}finally{db.close();}
});
