import {test,expect} from "bun:test";
import {WORLD_NO_COMPONENT_IDS,worldInstancePosition} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧊️instance-node/🟦️.tsx";

test("instance defaults preserve pose and stable identity",()=>{
 const explicit={id:"explicit",position:[1,2,3] as const},fallback={id:"fallback",y:4},fixed={id:"fixed",x:8,z:2};
 expect(worldInstancePosition(explicit,0)).toBe(explicit.position);
 const first=worldInstancePosition(fallback,2);expect(first).toEqual([2,4,0]);expect(worldInstancePosition(fallback,2)).toBe(first);
 expect(worldInstancePosition(fallback,3)).toEqual([3,4,0]);
 const position=worldInstancePosition(fixed,2);expect(position).toEqual([8,0,2]);expect(worldInstancePosition(fixed,3)).toBe(position);
 expect(WORLD_NO_COMPONENT_IDS.size).toBe(0);
});
