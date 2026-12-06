import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {join,resolve} from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "../🗄️broker/🧬️private-session.json" with {type:"json"};
import fixture from "./private-session.json" with {type:"json"};
import {readPrivateDevLocalHubLinkV1} from "../🗄️broker/🟦️.ts";

test("the private session link belongs to the exact served cut, origin, profile and diagnostics root",()=>{
 const db=new Database(":memory:"),validate=new Ajv2020({strict:true}).compile(schema),diagnostics=resolve("diagnostics"),sourceDigest="a".repeat(64),origin="http://127.0.0.1:8898",profileId="profile1",directory=join(diagnostics,"run","data"),runId="b".repeat(32);
 try{for(const row of fixture.cases){
  const value={version:1,directory:row.fault==="path"?resolve("outside","data"):directory,runId:row.fault==="run"?"invalid":runId,origin:row.fault==="origin"?"http://127.0.0.1:8899":origin,profileId:row.fault==="profile"?"profile2":profileId,sourceDigest:row.fault==="cut"?"c".repeat(64):sourceDigest,...(row.fault==="extra"?{secret:"not-an-argument"}:{})};
  const valid=Boolean(db.query("select ?='none'").values(row.fault)[0]![0]);expect(valid).toBe(row.accept);
  const read=()=>readPrivateDevLocalHubLinkV1(JSON.stringify(value),{diagnostics,sourceDigest,origin,profileId});
  if(valid){expect(validate(value)).toBe(true);expect(read()).toEqual(value);}else expect(read).toThrow();
 }}finally{db.close();}
});
