/** 📦️ Progress lines of tooling source and release units. */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{formatScriptProcessActivityV1}from"../../🟦️.ts";
import cases from"./🔣️.json" with{type:"json"};

test("tooling progress formats source and bounded release units",()=>{
 using db=new Database(":memory:");
 for(const row of cases){
  const actual=formatScriptProcessActivityV1({owner:"test",command:"repo:install",stage:"running",activity:{resource:row.resource,mode:"shared",elapsedMs:4000}},{SEMIO_LANGUAGE:"en"});
  const oracle=db.query("select json_extract(?, ?) as value").get(JSON.stringify(row),"$.expected") as {value:string|null};
  expect(actual).toBe(oracle.value);
 }
});
