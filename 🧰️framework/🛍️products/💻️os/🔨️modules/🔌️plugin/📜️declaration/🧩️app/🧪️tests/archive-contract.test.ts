import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import fixture from"./archive-contract.json" with{type:"json"};
test("the archive producer contract declares the exact mounted target and funded lifecycle",()=>{
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),target=source.match(/pub struct OriginalMediaArchiveTarget[^\{]*\{([^}]*)\}/u)?.[1],producer=source.match(/pub trait OriginalMediaArchiveProducer[^\{]*\{([\s\S]*?)\n\}/u)?.[1];expect([...source.matchAll(/pub struct OriginalMediaArchiveTarget/gu)]).toHaveLength(1);expect([...source.matchAll(/pub trait OriginalMediaArchiveProducer/gu)]).toHaveLength(1);expect(target).toBeDefined();expect(producer).toBeDefined();if(!target||!producer)throw Error("Original archive owner required");using db=new Database(":memory:");const fields=[...target.matchAll(/pub\s+(\w+)\s*:/gu)].map(match=>match[1]),methods=[...producer.matchAll(/fn\s+(\w+)\s*\(/gu)].map(match=>match[1]);expect(fields).toEqual(fixture.targetFields);expect(methods).toEqual(fixture.producerMethods);const oracle=db.query("select json_array_length(?1) fields, json_array_length(?2) methods, ?3 args").get(JSON.stringify(fields),JSON.stringify(methods),fixture.advanceArgumentCount);expect(oracle).toEqual({fields:4,methods:4,args:4});
});

test("archive ingress constructs the quoted awaiting-envelope replay owner",()=>{
 const app=readFileSync(new URL("../🎛️artifact-app-trait/🦀️.rs",import.meta.url),"utf8"),ingress=readFileSync(new URL("../../../🧵️instance/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs",import.meta.url),"utf8");
 const initializer=app.match(/fn build_original_archive_initializer\s*\([\s\S]*?\n    \}/u)?.[0]??"",quote=app.match(/fn original_genesis_initializer_demand\s*\([\s\S]*?\n    \}/u)?.[0]??"";
 using db=new Database(":memory:");const actual={method:Number(initializer.includes(fixture.initializer.method)),constructor:Number(initializer.includes(fixture.initializer.constructor)),demand:Number(quote.includes("awaiting_envelope_birth_demands")&&ingress.includes("A::"+fixture.initializer.demand)),call:Number(ingress.includes("A::"+fixture.initializer.method))};expect(db.query("select ?1 method, ?2 constructor, ?3 demand, ?4 call").get(actual.method,actual.constructor,actual.demand,actual.call)).toEqual({method:1,constructor:1,demand:1,call:1});
});
