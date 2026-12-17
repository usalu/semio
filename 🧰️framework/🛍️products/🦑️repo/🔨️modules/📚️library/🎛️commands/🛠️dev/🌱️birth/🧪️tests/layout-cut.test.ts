import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./layout-cut.json" with {type:"json"};
import {rootDevPlaygroundPreparedChildV1,rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import {sourceCutResumeArgumentsV1} from "../📸️cut-flag/🟦️.ts";

test("Layout source cut resumes with its retained digest and preserves request restrictions",()=>{
 const digest="a".repeat(64),db=new Database(":memory:"),validate=new Ajv({strict:false}).compile(schema.$defs.PlaygroundRequest);
 try{for(const row of fixture.cases){const flag=row.flag.replace("{digest}",digest),args=["dev","playground","layout",row.renderer,row.profile,...row.fresh?["--fresh-lane"]:[],flag],request=rootDevPlaygroundRequestV1(args),oracle=db.query<{accepted:number},[string,string,number]>("select ?1='react' and ?2='prototype' and ?3=0 accepted").get(row.renderer,row.profile,Number(row.fresh));expect(Boolean(request)).toBe(row.accepted);expect(Boolean(oracle?.accepted)).toBe(row.accepted);if(request)expect(validate(request)).toBe(true);}
  const original=["dev","playground","layout","react","prototype","--source-cut"],retained=sourceCutResumeArgumentsV1(original,digest);expect(retained?.at(-1)).toBe("--source-cut="+digest);expect(rootDevPlaygroundRequestV1(retained!)?.sourceCutDigest).toBe(digest);expect(rootDevPlaygroundPreparedChildV1(retained!)).toBeUndefined();expect(rootDevPlaygroundRequestV1(["dev","playground","layout","react","prototype","--serve-existing","--source-cut="+digest])).toBeNull();
 }finally{db.close();}
});
