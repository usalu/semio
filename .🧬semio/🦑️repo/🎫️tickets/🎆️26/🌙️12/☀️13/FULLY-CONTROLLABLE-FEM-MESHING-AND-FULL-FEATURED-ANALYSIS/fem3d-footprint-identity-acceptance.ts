import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { Database } from "bun:sqlite";
const root = resolve(import.meta.dir, "../../../../../../..");
const require = createRequire(join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/package.json"));
const Ajv = require("ajv");
const fixture = JSON.parse(readFileSync(join(import.meta.dir,"fem3d-footprint-identity-acceptance.json"),"utf8"));
const schema = JSON.parse(readFileSync(join(import.meta.dir,"fem3d-footprint-identity-acceptance.schema.json"),"utf8"));
const validate = new Ajv({strict:false}).compile(schema);
if (!validate(fixture)) throw Error(JSON.stringify(validate.errors));
const states = fixture.states, e = fixture.expectations;
function index(state) {
  const rings = [state.outline, ...state.holes], ids = state.footprintVertexIds;
  if (rings.length !== ids.length || rings.some((ring,i) => ring.length !== ids[i].length)) throw Error("shape mismatch");
  const map = new Map();
  ids.forEach((ring,r) => ring.forEach((id,v) => { if(map.has(id)) throw Error("duplicate identity"); map.set(id,{r,v,point:rings[r][v]}); }));
  return map;
}
function edge(state, a, b) { const i = index(state), x=i.get(a), y=i.get(b); return !!x && !!y && x.r===y.r && (x.v+1)%state.footprintVertexIds[x.r].length===y.v; }
const birth=index(states.birth), reordered=index(states.reordered), replaced=index(states.replacement), restored=index(states.restored);
if (JSON.stringify(birth.get(e.stableVertex).point)!==JSON.stringify(reordered.get(e.stableVertex).point) || birth.get(e.stableVertex).v===reordered.get(e.stableVertex).v) throw Error("reorder identity");
if (!birth.has(e.removedVertex) || replaced.has(e.removedVertex) || !replaced.has(e.replacementVertex) || restored.has(e.replacementVertex) || JSON.stringify(states.birth)!==JSON.stringify(states.restored)) throw Error("replacement/inverse identity");
if (!edge(states.birth,...e.directedEdge) || !edge(states.reordered,...e.directedEdge) || edge(states.replacement,...e.directedEdge) || !edge(states.restored,...e.directedEdge)) throw Error("edge identity");
const malformed=structuredClone(states.birth); malformed.footprintVertexIds[1][0]=malformed.footprintVertexIds[0][0];
let refused=false; try {index(malformed)} catch {refused=true} if(!refused) throw Error("cross-ring duplicate accepted");
const mutations=JSON.parse(readFileSync(join(import.meta.dir,"fem3d-footprint-identity-mutations.json"),"utf8"));
const mutationSchema=JSON.parse(readFileSync(join(import.meta.dir,"fem3d-footprint-identity-mutations.schema.json"),"utf8"));
if (!new Ajv({strict:false}).validate(mutationSchema,mutations)) throw Error("mutation fixture schema");
for(const test of mutations) {
 const before=states[test.from], after=states[test.to];
 if (!index(before).has(e.removedVertex) && test.action!=="inverse") throw Error(`${test.id}: invalid source`);
 if(index(after).has(e.removedVertex)!==test.expectedVertex || edge(after,...e.directedEdge)!==test.expectedEdge) throw Error(`${test.id}: mutation identity mismatch`);
}
const db=new Database(":memory:");
db.exec("CREATE TABLE outline (ordinal INTEGER PRIMARY KEY, vertex_id TEXT NOT NULL, x REAL NOT NULL, y REAL NOT NULL); CREATE TABLE hole (ring INTEGER NOT NULL, ordinal INTEGER NOT NULL, vertex_id TEXT NOT NULL, x REAL NOT NULL, y REAL NOT NULL, PRIMARY KEY(ring,ordinal)); CREATE TABLE ring (ordinal INTEGER PRIMARY KEY)");
for(const [name,state] of Object.entries(states)) {
 db.exec("DELETE FROM outline; DELETE FROM hole; DELETE FROM ring");
 state.outline.forEach((point,i)=>db.query("INSERT INTO outline VALUES (?,?,?,?)").run(i,state.footprintVertexIds[0][i],...point));
 state.holes.forEach((ring,r)=>{db.query("INSERT INTO ring VALUES (?)").run(r);ring.forEach((point,i)=>db.query("INSERT INTO hole VALUES (?,?,?,?,?)").run(r,i,state.footprintVertexIds[r+1][i],...point));});
 const outer=db.query("SELECT vertex_id,x,y FROM outline ORDER BY ordinal").all();
 const holes=db.query("SELECT ring,ordinal,vertex_id,x,y FROM hole ORDER BY ring,ordinal").all();
 const expected=[...state.footprintVertexIds[0],...state.footprintVertexIds.slice(1).flat()];
 if(JSON.stringify([...outer,...holes].map(row=>row.vertex_id))!==JSON.stringify(expected) || db.query("SELECT count(*) AS n FROM ring").get().n!==state.holes.length) throw Error(`${name}: SQLite identity loss`);
 const expectedPoints=[...state.outline,...state.holes.flat()];
 if ([...outer,...holes].some((row,i)=>!Object.is(row.x,expectedPoints[i][0]) || !Object.is(row.y,expectedPoints[i][1]))) throw Error(`${name}: SQLite coordinate loss`);
}
db.close();
const exactDb = new Database(":memory:", {safeIntegers:true});
exactDb.exec(readFileSync(join(import.meta.dir,"fem3d-footprint-identity-sql-rows.sql"),"utf8"));

const bits = n => {const bytes=new ArrayBuffer(8), view=new DataView(bytes);view.setFloat64(0,n,false);return view.getBigInt64(0,false)};
const fromBits = n => {const bytes=new ArrayBuffer(8), view=new DataView(bytes);view.setBigInt64(0,n,false);return view.getFloat64(0,false)};
const f=fixture.solidFields;
exactDb.query("INSERT INTO fem3d_document VALUES(1)").run();
exactDb.query("INSERT INTO fem3d_solid VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)").run(1,1,0,fixture.solidId,f.name,f.baseZ,f.height,String(f.layers),f.meshSize,f.materialId,f.axis,bits(f.baseZ),"finite",bits(f.height),"finite",bits(f.meshSize),"finite");
const solid=exactDb.query("SELECT * FROM fem3d_solid WHERE id=1").get();
if(solid.authored_id!==fixture.solidId || solid.name!==f.name || !Object.is(fromBits(solid.base_z_ieee754_bits),f.baseZ) || !Object.is(fromBits(solid.height_ieee754_bits),f.height) || solid.layers!==String(f.layers) || !Object.is(fromBits(solid.mesh_size_ieee754_bits),f.meshSize) || solid.material_id!==f.materialId || solid.axis!==f.axis) throw Error("non-footprint solid field changed");
for(const state of Object.values(states)) {
 exactDb.exec("DELETE FROM fem3d_outline_vertex; DELETE FROM fem3d_hole_vertex; DELETE FROM fem3d_hole");
 const outer=exactDb.query("INSERT INTO fem3d_outline_vertex VALUES(?,?,?,?,?,?,?,?,?,?)");
 const hole=exactDb.query("INSERT INTO fem3d_hole_vertex VALUES(?,?,?,?,?,?,?,?,?,?)");
 let rowId=1;
 state.outline.forEach((point,i)=>outer.run(rowId++,1,i,point[0],point[1],state.footprintVertexIds[0][i],bits(point[0]),"finite",bits(point[1]),"finite"));
 state.holes.forEach((ring,r)=>{exactDb.query("INSERT INTO fem3d_hole VALUES(?,?,?)").run(r+1,1,r);ring.forEach((point,i)=>hole.run(rowId++,r+1,i,point[0],point[1],state.footprintVertexIds[r+1][i],bits(point[0]),"finite",bits(point[1]),"finite"));});
 const actual=[...exactDb.query("SELECT authored_id,x_ieee754_bits,y_ieee754_bits FROM fem3d_outline_vertex ORDER BY ordinal").all(),...exactDb.query("SELECT authored_id,x_ieee754_bits,y_ieee754_bits FROM fem3d_hole_vertex ORDER BY hole_id,ordinal").all()];
 const ids=state.footprintVertexIds.flat(), points=[...state.outline,...state.holes.flat()];
 if(actual.length!==ids.length || actual.some((row,i)=>row.authored_id!==ids[i] || !Object.is(fromBits(row.x_ieee754_bits),points[i][0]) || !Object.is(fromBits(row.y_ieee754_bits),points[i][1]))) throw Error("SQL identity or binary64 sidecar differs");
}
exactDb.close();
console.log("PASS Ajv shape, exact identity/edge laws and independent SQLite ordering");
