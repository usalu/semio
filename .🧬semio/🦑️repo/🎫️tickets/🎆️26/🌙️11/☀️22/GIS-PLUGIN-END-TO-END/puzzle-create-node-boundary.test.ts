import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import fixture from "./puzzle-create-node-boundary-fixture.json" with {type:"json"};
test("editor creation uses the canonical preparation module through the text-inverse boundary",()=>{
 const base=resolve("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any"),mirror=readFileSync(resolve(base,"🧬️schema/🧬️mutations/🔤️text/↩️inverse/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"),"utf8"),provider=readFileSync(resolve(base,"🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"),"utf8"),db=new Database(":memory:");try{
 const row=db.query("select json_extract(?, '$.module') as name").get(JSON.stringify(fixture)) as {name:string};expect(mirror).toContain("pub use semio_s_artifact_puzzle_2d_mutations::standards::v1::subsets::any::schema::preparation::"+row.name+";");expect(provider).toContain("pub mod "+row.name+";");
 const preparation=readFileSync(resolve(base,"🧬️schema/🧬️mutations/🟢️node/🌱create-node/🎮️prepare/🦀️.rs"),"utf8"),inverse=readFileSync(resolve(base,"🧬️schema/🧬️mutations/🟢️node/🌱create-node/🎮️prepare/↩️inverse/🦀️.rs"),"utf8");expect(preparation).toContain("pub mod inverse;");expect(preparation).toContain("pub mod candidate;");expect(inverse).toContain("pub type Puzzle2dCreateNodeInverseCursor");
 for(const source of ["✏️editor/🧰️kit/↩️inverse-receiving/🦀️.rs","✏️editor/🧰️kit/📸️candidate-receiving/🦀️.rs","✏️editor/🧰️kit/📦️create-output/🦀️.rs"])expect(readFileSync(resolve(base,source),"utf8")).toContain("schema::preparation::"+row.name+"::");
 }finally{db.close();}
});
