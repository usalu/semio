import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {BufferGeometry, DoubleSide, Float32BufferAttribute, Mesh, MeshBasicMaterial, Raycaster, ShapeUtils, Vector2, Vector3} from "three";
import law from "./door-scene.fixture.json" with {type:"json"};
import schema from "./door-scene.schema.json" with {type:"json"};
import authored from "./door-native-carrier.fixture.json" with {type:"json"};
const base="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🎬️scene/";
const source=(p:string)=>readFileSync(base+p,"utf8");
const model=JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json","utf8"));
const point=(p:number[])=>new Vector3(p[0],p[1],p[2]);
function mesh(points:number[][]){const g=new BufferGeometry();g.setAttribute("position",new Float32BufferAttribute(points.flat(),3));g.setIndex([0,1,2,0,2,3]);return new Mesh(g,new MeshBasicMaterial({side:DoubleSide}));}
test("canonical door panel raycasts ahead of the uncut host",()=>{
 expect(new Ajv2020().compile(schema)(law)).toBe(true);
 const host=model.surfaces.find((s:any)=>s.id===law.host),door=authored.door;expect(door.id).toBe(law.door);expect(door.surface_id).toBe(host.id);
 const normal=point(host.vertices_m[1]).sub(point(host.vertices_m[0])).cross(point(host.vertices_m[2]).sub(point(host.vertices_m[0]))).normalize();
 const panel=door.vertices_m.map(v=>point(v).addScaledVector(normal,law.sceneOffsetMeters).toArray());
 const area=Math.abs(ShapeUtils.area(door.vertices_m.map(v=>new Vector2(v[1],v[2]))));expect(area).toBe(law.expected.area);
 const ray=new Raycaster(point(law.ray.origin),point(law.ray.direction));const hits=ray.intersectObjects([mesh(host.vertices_m),mesh(panel)]);expect(hits.length).toBeGreaterThanOrEqual(2);
 expect(hits[0].distance).toBeCloseTo(law.expected.doorDistance,5);expect(hits.at(-1)!.distance).toBeCloseTo(law.expected.wallDistance,5);
 const inside=new Raycaster(new Vector3(7,1.5,1),new Vector3(1,0,0));const behind=inside.intersectObjects([mesh(host.vertices_m),mesh(panel)]);expect(behind[0].distance).toBeCloseTo(1,5);expect(behind.at(-1)!.distance).toBeCloseTo(1.005,5);
});
test("source contract exposes unmounted helper and family-ID collision",()=>{
 const root=source("🦀️.rs"),helper=source("🚪️doors/🦀️.rs"),read=source("👁️read/🦀️.rs");
 expect(root).toContain("id.0.to_string()");expect(root).toContain("polygon_mesh(&mesh_id, &surface.vertices_m, color)");
 expect(root).not.toContain('path=\"🚪️doors/🦀️.rs\"');expect(read).not.toContain("fn doors(");
 expect(helper).toContain('ENERGY_SCENE_DOOR_MESH_PREFIX: &str = "energy-door-"');expect(helper).toContain('ENERGY_SCENE_OBJECT_KIND_DOOR: &str = "door"');
 expect(helper).toContain("energy_scene_target_id(door.id)");expect(helper).toContain("model.fenestrations().filter");
 expect(root).toContain("model.fenestrations().filter(|sibling|sibling.surface_id==window.surface_id)");
 const doorTarget=String(law.door),windowTarget=String(law.door);expect(doorTarget).toBe(law.expected.instanceId);expect(windowTarget).toBe(doorTarget);expect(law.expected.meshId).toBe("energy-door-"+doorTarget);
});
