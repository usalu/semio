import{expect,test}from"bun:test";
import Ajv from"ajv";
import document from"../../🔣️.json"with{type:"json"};
import cases from"./🧫️fixtures/🔣️.json"with{type:"json"};
test("a third-party validator admits exactly the fixture history and state tool inputs",()=>{
 const oracle=new Ajv({strict:false,allErrors:true});
 const defs=document.$defs as unknown as Record<string,object>;
 for(const{shape,value,valid}of cases)expect(oracle.validate(defs[shape],value),`${shape} ${JSON.stringify(value)}`).toBe(valid);
});
