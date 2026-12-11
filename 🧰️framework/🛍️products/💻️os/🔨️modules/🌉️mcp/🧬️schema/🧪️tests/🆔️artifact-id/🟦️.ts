import{expect,test}from"bun:test";
import Ajv from"ajv";
import document from"../../🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};
type Row={shape:string;property:string};
const defs=document.$defs as unknown as Record<string,{properties:Record<string,unknown>}>;
test("every gateway input admits exactly the fixture artifact ids under a third-party validator",()=>{
 const oracle=new Ajv({strict:false,allErrors:true});
 for(const{shape,property}of fixture.shapes as Row[]){
  const check=oracle.compile(defs[shape].properties[property] as object);
  for(const id of fixture.valid)expect(check(id),`${shape}.${property} admits ${JSON.stringify(id)}`).toBe(true);
  for(const id of fixture.invalid)expect(check(id),`${shape}.${property} refuses ${JSON.stringify(id)}`).toBe(false);
 }
});
test("the fixture pattern is the committed grammar",()=>{
 for(const{shape,property}of fixture.shapes as Row[]){
  const node=defs[shape].properties[property] as{pattern:string;maxLength:number;minLength:number};
  expect(node.pattern).toBe(fixture.pattern);expect(node.maxLength).toBe(fixture.maxLength);expect(node.minLength).toBe(1);
 }
});
