import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {pdfCosFromNativeJson} from "../../../../../../🚪️io/📝️text/📸️snapshot/🪪️native-json/🟦️.ts";
import fixture from "../../../../../../🧪️tests/🧫️fixtures/📸️snapshot/🌱️value/🧬️octets/🛫️cos-output.json";
import schema from "../../🧬️schema/🛫️cos-output.json";
test("all ten COS wire tags retain independent JSON and intrinsic octet identities",()=>{
 const validate=new Ajv({strict:true}).compile(schema);
 expect(fixture.cases.length).toBe(10);
 for(const entry of fixture.cases)expect(validate(entry.wire),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:");try{db.run("CREATE TABLE wire(ordinal INTEGER PRIMARY KEY,body TEXT NOT NULL CHECK(json_valid(body)))");for(const[index,entry]of fixture.cases.entries())db.query("INSERT INTO wire VALUES(?,?)").run(index,JSON.stringify(entry.wire));
 expect(db.query("SELECT json_extract(body,'$.kind') AS kind FROM wire ORDER BY ordinal").all()).toEqual(fixture.cases.map(entry=>({kind:entry.wire.kind})));
 expect(db.query("SELECT body FROM wire ORDER BY ordinal").all().map(row=>JSON.parse((row as {body:string}).body))).toEqual(fixture.cases.map(entry=>entry.wire));
 for(const {wire} of fixture.cases){
  const owned=pdfCosFromNativeJson(wire);
  if(owned.kind==="str"||owned.kind==="stream"){
   const bytes=Uint8Array.from(owned.kind==="str"?owned.value:owned.data);
   expect(db.query("SELECT hex(?) AS octets").get(bytes)).toEqual({octets:"00FF25"});
  }
 }
 }finally{db.close();}console.log(`pdf-cos-output tags=${fixture.cases.length} intrinsic-octet-witnesses=2`);
});
