import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import law from "./door-native-carrier.fixture.json" with {type:"json"};
test("managed scene law binds exact canonical host and authored ring",()=>{
 const root=process.cwd(),stage=readPatchStageV1(root,resolve(import.meta.dir,"🗑️generated/door-scene-projection"),readLandPolicyV1());stage.verify();stage.verifyInputs(root);
 const engine="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/",name=engine+"🎬️scene/🧪️tests/🔬️unit/🦀️.rs",native=Buffer.from(stage.changeset.bytes.get(name)!).toString();
 const num=(x:number)=>Number.isInteger(x)?x.toFixed(1):String(x),points=law.door.vertices_m.map(v=>`[${v.map(num).join(", ")}]`).join(", ");expect(native).toContain(`let door_ring = vec![${points}];`);expect(native).toContain('row.id == EntityId(41)');expect(native).toContain('crate::precompute::place_aperture');
 const source=readFileSync(engine+"🧠️precompute/🔺️geometry-and-enclosure-factors/🦀️.rs","utf8");expect(source).toContain('if !own_vertices.is_empty() {\n        return own_vertices.to_vec();\n    }');
 const scene=readFileSync(engine+"🎬️scene/🦀️.rs","utf8");expect(scene).toContain('polygon_mesh(&mesh_id, &surface.vertices_m, color)');expect(scene).toContain('ENERGY_SCENE_WINDOW_OFFSET_M: f64 = 0.005');
});
