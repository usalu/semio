import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import fixture from"./archive-contract.json" with{type:"json"};
test("the archive producer contract declares the exact mounted target and funded lifecycle",()=>{
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),target=source.match(/pub struct OriginalMediaArchiveTarget[^\{]*\{([^}]*)\}/u)?.[1],producer=source.match(/pub trait OriginalMediaArchiveProducer[^\{]*\{([\s\S]*?)\n\}/u)?.[1];expect([...source.matchAll(/pub struct OriginalMediaArchiveTarget/gu)]).toHaveLength(1);expect([...source.matchAll(/pub trait OriginalMediaArchiveProducer/gu)]).toHaveLength(1);expect(target).toBeDefined();expect(producer).toBeDefined();if(!target||!producer)throw Error("Original archive owner required");using db=new Database(":memory:");const fields=[...target.matchAll(/pub\s+(\w+)\s*:/gu)].map(match=>match[1]),methods=[...producer.matchAll(/fn\s+(\w+)\s*\(/gu)].map(match=>match[1]);expect(fields).toEqual(fixture.targetFields);expect(methods).toEqual(fixture.producerMethods);const oracle=db.query("select json_array_length(?1) fields, json_array_length(?2) methods, ?3 args").get(JSON.stringify(fields),JSON.stringify(methods),fixture.advanceArgumentCount);expect(oracle).toEqual({fields:4,methods:4,args:4});
});
