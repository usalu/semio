import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import fixture from "./puzzle-text-inverse-fixture.json" with {type:"json"};
test("text inverse imports the canonical original mutation modules",()=>{
 const base=resolve("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"),source=readFileSync(resolve(base,"🧬️mutations/🔤️text/↩️inverse/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"),"utf8"),provider=readFileSync(resolve(base,"📸️snapshot/🧪️tests/🧬️retained-clone/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"),"utf8"),db=new Database(":memory:");
 try{expect(source).toContain("pub use semio_s_artifact_puzzle_2d_mutations::standards::v1::subsets::any::schema::mutations::*;");for(const {value} of db.query("select value from json_each(?)").all(JSON.stringify(fixture.modules)) as {value:string}[]){expect(provider).toContain("pub mod "+value+" {");expect(source).not.toContain("pub mod "+value+" {");}}finally{db.close();}
});
