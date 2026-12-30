import {Database} from "bun:sqlite";
const fixture=await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🧭️gumball/🧪️tests/🔣️.json").json();
const db=new Database(":memory:");
const stats=db.query("with recursive ids(i) as (select 0 union all select i+1 from ids where i+1<?1), points as (select i as x, 3*i+1 as y,-i as z from ids) select avg(x) mx, avg(y) my, avg(z) mz, (min(x)+max(x))/2.0 bx,(min(y)+max(y))/2.0 by,(min(z)+max(z))/2.0 bz from points").get(fixture.pivotStreams.points);
for(const [kind,provided] of [["median",[stats.mx,stats.my,stats.mz]],["bounds",[stats.bx,stats.by,stats.bz]]]) {
 if(JSON.stringify(provided)!==JSON.stringify(fixture.pivotStreams.samples.find(r=>r.kind===kind).expected))throw new Error(JSON.stringify({kind,provided}));
}
console.log(fixture.pivotStreams.points+" positions checked by SQLite");
const kit=await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🧭️gumball/🦀️.rs").text(), model=await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs").text();
const current=model.split("fn gumball_pivot(")[1]?.split("fn component_vertices(")[0]??"";
if(!kit.includes("pub fn of_iter(")||current.includes("Vec<[f64; 3]>")||/vertices: Vec<VertexId> = \(0\.\./.test(current)||!current.includes("pivot.of_iter("))throw new Error("the active Model still materialises the selected mesh positions before picking its pivot");
console.log("The live Model pivot consumes the bounded iterator");

const transform=await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧲️transform/🦀️.rs").text();
const commit=transform.split("pub fn lowpoly_gumball_leaves(")[1]?.split("fn gumball_emit(")[0]??"";
if (!commit.includes("component_pivot_in_mesh_iter(") || commit.includes("Vec<[f64; 3]>") || commit.includes(".face_vertex_ids(")) throw new Error("the commit path copies all pivot points instead of streaming placement");
console.log("The live mutation consumes one pivot stream and skips it when translating");
