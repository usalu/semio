import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./🔣️.json" with {type:"json"};

test("the diff boundary validator is exposed through both XML snapshot crates",()=>{
 const read=(relative:string)=>readFileSync(new URL(relative,import.meta.url),"utf8"),document=read("../../📃️document/📦️packages/🦀️rust/🦀️.rs"),definition=read("../../🦀️.rs"),snapshot=read("../../📦️packages/🦀️rust/🦀️.rs"),schema=read("../../../📦️packages/🦀️rust/🦀️.rs"),diff=read("../../../🔺️diff/🦀️.rs");
 const exports=snapshot.match(/pub use semio_s_artifact_stdio_xml_snapshot_document::snapshot::\{([^}]+)\}/s)?.[1]?.split(",").map(name=>name.trim())??[];
 const sql=new Database(":memory:");try{const expected=sql.query("select json_extract(?, '$.symbol') as symbol").get(JSON.stringify(fixture)) as {symbol:string};expect(exports).toContain(expected.symbol);expect(definition).toContain("pub fn "+expected.symbol+"(");expect(document).toContain("pub mod snapshot;");expect(schema).toContain("pub use "+fixture.snapshot+"::standards::v1_0::subsets::base::schema::snapshot::*;");expect(diff).toContain("use crate::schema::snapshot::{"+expected.symbol+",");}finally{sql.close();}
});
