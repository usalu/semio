import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./seed-identities.json" with {type:"json"};

test("native cursor seed plans have distinct stable identities",async()=>{
 const ids=[fixture.scalar,fixture.string,...fixture.tupleNames.map(name=>fixture.tuplePrefix+name+"/v1"),fixture.orderedMap],db=new Database(":memory:");
 try{const row=db.query("select count(*) n,count(distinct value) unique_count from json_each(?1)").get(JSON.stringify(ids)) as {n:number;unique_count:number};expect(row.n).toBe(5);expect(row.unique_count).toBe(row.n);}finally{db.close();}
 const scalar=await Bun.file(new URL("../🔢️scalar/🦀️.rs",import.meta.url)).text(),string=await Bun.file(new URL("../🔤️string/🦀️.rs",import.meta.url)).text(),tuple=await Bun.file(new URL("../🧱️tuple/🦀️.rs",import.meta.url)).text();
 expect(scalar).toContain(`NativeSeedTemplate::fields("${fixture.scalar}"`);expect(string).toContain(`NativeSeedTemplate::fields("${fixture.string}"`);expect(tuple).toContain(`concat!("${fixture.tuplePrefix}",stringify!($dcursor),"/v1")`);for(const name of fixture.tupleNames)expect(tuple).toContain(`retained_clone_tuple!(${name},`);
 const map=await Bun.file(new URL("../../🗺️ordered-map/🔁️clone-cursor/🦀️.rs",import.meta.url)).text();expect(map).toContain(`NativeSeedTemplate::fields("${fixture.orderedMap}"`);
});
