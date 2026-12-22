import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./flow-cut.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";

test("only Flow React prototype admits its prepared cut",()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:false}).compile(schema.$defs.PlaygroundRequest);
 try{for(const row of fixture){const digest=row.flag.startsWith("--source-cut=")?row.flag.slice(13):undefined,request={variant:"flow",renderer:row.renderer,profile:row.profile,sourceCut:true,...(digest===undefined?{}:{sourceCutDigest:digest})};
  const oracle=db.query("select ?1='react' and ?2='prototype' and (?3 is null or (length(?3)=64 and ?3 not glob '*[^0-9a-f]*')) accepted").get(row.renderer,row.profile,digest??null) as {accepted:number};
  expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(Boolean(validate(request))).toBe(row.accepted);expect(Boolean(rootDevPlaygroundRequestV1(["dev","playground","flow",row.renderer,row.profile,row.flag]))).toBe(row.accepted);
 }
 for(const tail of [["--fresh-lane","--source-cut"],["--compiler-placement=repository","--source-cut"],["--source-snapshot="+"a".repeat(64),"--source-cut"],["--published-emitter","x","--source-cut"]])expect(rootDevPlaygroundRequestV1(["dev","playground","flow","react","prototype",...tail])).toBeNull();
 expect(rootDevPlaygroundRequestV1(["dev","playground","flow","react","prototype","--source-cut=xlsx@"+"a".repeat(64)])).toBeNull();
 }finally{db.close();}
});
