import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./fields.json";
test("every history decoder field has exactly one initialization owner",async()=>{
 const decoder=await Bun.file(new URL("../../🦀️.rs",import.meta.url)).text(),staged=await Bun.file(new URL("../🦀️.rs",import.meta.url)).text();
 const definition=decoder.match(/pub struct RetainedHistorySourceDecode\{([^\n]*)\}/u)?.[1],metadata=decoder.match(/original_empty_fields!\(EMPTY_METADATA_FIELDS,empty_metadata_demand,initialize_empty_metadata;([\s\S]*?)\);/u)?.[1];
 expect(definition).toBeDefined();expect(metadata).toBeDefined();
 const fields=[...definition!.matchAll(/\b([a-z_]+):(?!:)/gu)].map(match=>match[1]!);const actual=[...metadata!.matchAll(/\b([a-z_]+)\s*=/gu)].map(match=>match[1]!);
 const db=new Database(":memory:");try{db.exec("CREATE TABLE fields(name TEXT PRIMARY KEY, category TEXT NOT NULL)");const put=db.query("INSERT INTO fields VALUES(?,?)");for(const [category,names] of Object.entries(fixture))for(const name of names)put.run(name,category);expect(db.query<{name:string},[]>("SELECT name FROM fields ORDER BY name").all().map(row=>row.name)).toEqual([...fields].sort());expect(db.query<{name:string},[]>("SELECT name FROM fields WHERE category='metadata' ORDER BY name").all().map(row=>row.name)).toEqual([...actual].sort());for(const name of [...fixture.staged,...fixture.publication])expect(staged).toContain(`(*target).${name}`);}finally{db.close();}
});
