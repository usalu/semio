import Ajv from "ajv";
import {Database} from "bun:sqlite";
const fixture=await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/🪞️face-row-target/🔣️.json").json(), valid=new Ajv({strict:true}).compile(await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔷️mesh-edit/🧬️schema/🪞️face-row-target/🔣️.json").json());
const db=new Database(":memory:");
db.exec("create table owners(id text primary key, revision text, locked integer)");
for(const row of fixture.rows) db.run("insert into owners values(?,?,?)",[row.objectId,row.revision,+row.locked]);
for(const {args,result} of fixture.exactCases){
 const row=valid(args)?db.query("select id from owners where id=? and revision=? and locked=0").get(args.objectId,args.meshRevision):null;
 if((row?.id??null)!==result)throw new Error(JSON.stringify({args,result,row}));
}
for(const {elements,offset,rows,expected} of fixture.panes){
 const found=db.query("with recursive ids(i) as (select ?1 where ?1<?2 and ?3>0 union all select i+1 from ids where i+1<min(?2,?1+?3)) select i from ids").all(offset,elements,rows).map(row=>row.i);
 if(JSON.stringify(found)!==JSON.stringify(expected))throw new Error(JSON.stringify({found,expected}));
}
console.log(fixture.exactCases.length+" exact face owner cases and "+fixture.panes.length+" virtual-row cases agree with SQLite");
const paths={"panel":"✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🦀️.rs","command":"✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔷️mesh-edit/🦀️.rs","bridge":"✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️args-bridge/🦀️.rs","mounted":"✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/🦀️.rs"};
const panel=await Bun.file(paths.panel).text(),command=await Bun.file(paths.command).text(),bridge=await Bun.file(paths.bridge).text();
const faults=[];
const row=panel.split("fn with_flip_normal")[1]?.split("fn element_row")[0]??"";
if(!row.includes('"objectId"')||!row.includes('"meshRevision"')||!row.includes('"faceIds"'))faults.push("Artifact face action omits its exact mesh owner");
const handler=command.split("pub mod flip_faces")[1]?.split("pub mod merge")[0]??"";
if(!handler.includes("face_row_owner")||!handler.includes("ctx.set_selection_object_id(Some(owner.id.clone()))")||!handler.includes("object.mesh.as_ref()")||!handler.includes("mesh.child_id == revision"))faults.push("face row command does not bind and verify the captured mesh");
const bridgeArm=bridge.split('"flipFaces" =>')[1]?.split("\n")[0]??"";
if(!bridgeArm.includes('"objectId"')||!bridgeArm.includes('"meshRevision"'))faults.push("action bridge does not preserve the mesh owner");
const roster=panel.split("struct ComponentGroup")[1]?.split("struct RowFlags")[0]??"";
if(roster.includes("Vec<u32>")||!roster.includes("tree_window_indexed_item"))faults.push("virtual component rows still materialise total-sized ID arrays");
if(faults.length){console.error(faults.join("\n"));process.exitCode=1;}else console.log("The panel, command bridge, and indexed row producer preserve the independent contracts");
