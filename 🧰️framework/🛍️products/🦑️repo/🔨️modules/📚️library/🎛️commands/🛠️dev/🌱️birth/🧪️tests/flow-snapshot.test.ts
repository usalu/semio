import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./flow-snapshot.json" with {type:"json"};
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";

test("retained checkout selection is admitted only for Flow prototype React",()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:false}).compile(schema.$defs.PlaygroundRequest);
 try { for(const row of fixture.cases){
  const oracle=db.query("select ?1='flow' and ?2='react' and ?3='prototype' and length(?4)=64 and ?4 not glob '*[^0-9a-f]*' accepted").get(row.variant,row.renderer,row.profile,row.digest) as {accepted:number};
  const request=rootDevPlaygroundRequestV1(["dev","playground",row.variant,row.renderer,row.profile,"--source-snapshot="+row.digest]);
  expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(Boolean(request)).toBe(row.accepted);
  expect(Boolean(validate({variant:row.variant,renderer:row.renderer,profile:row.profile,sourceSnapshotDigest:row.digest}))).toBe(row.accepted);
 }
 const base=["dev","playground","flow","react","prototype"],flag="--source-snapshot="+"a".repeat(64);
 for(const tail of [[flag,flag],["--fresh-lane",flag],["--serve-existing",flag],["--source-cut",flag]])expect(rootDevPlaygroundRequestV1([...base,...tail])).toBeNull();
 const placement="--compiler-placement=repository";
 expect(rootDevPlaygroundRequestV1([...base,flag,placement])?.compilerPlacement).toBe("repository");
 expect(rootDevPlaygroundRequestV1([...base,placement])?.compilerPlacement).toBe("repository");
 expect(rootDevPlaygroundRequestV1([...base,flag,placement,placement])).toBeNull();
 expect(validate({variant:"flow",renderer:"react",profile:"prototype",sourceSnapshotDigest:"a".repeat(64),compilerPlacement:"repository"})).toBe(true);
 expect(validate({variant:"flow",renderer:"react",profile:"prototype",compilerPlacement:"repository"})).toBe(true);
 for(const row of fixture.placements){
  const oracle=db.query("select ?1='flow' and ?2='react' and ?3='prototype' and not exists(select 1 from json_each(?4) where value not like '--source-snapshot=%') accepted").get(row.variant,row.renderer,row.profile,JSON.stringify(row.extra)) as {accepted:number};
  expect(Boolean(oracle.accepted)).toBe(row.accepted);
  expect(Boolean(rootDevPlaygroundRequestV1(["dev","playground",row.variant,row.renderer,row.profile,placement,...row.extra]))).toBe(row.accepted);
 }
 } finally {db.close();}
});
