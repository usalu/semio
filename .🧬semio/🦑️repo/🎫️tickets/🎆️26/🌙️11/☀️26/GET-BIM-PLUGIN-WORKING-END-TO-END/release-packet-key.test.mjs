import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import rows from "./release-packet-key-vectors.json" with {type:"json"};
import schema from "./release-packet-key.schema.json" with {type:"json"};
import {releasePacketKeyV1} from "./release-packet-key.mjs";
test("release evidence identity matches an independent SQLite JSON oracle",()=>{
 const db=new Database(":memory:");const seen=new Set(),validate=new Ajv().compile(schema);
 try{for(const row of rows){
  expect(validate({source:row.source,binary:row.binary,observation:row.observation})).toBe(row.valid);
  if(!row.valid){expect(()=>releasePacketKeyV1(row)).toThrow();continue;}
  const {wire}=db.query("select json_array(1,?1,?2,?3) wire").get(row.source,row.binary,row.observation);
  const expected=createHash("sha256").update(wire).digest("hex"),actual=releasePacketKeyV1(row);
  expect(actual).toBe(expected);expect(seen.has(actual)).toBe(false);seen.add(actual);
 }}finally{db.close();}
});
