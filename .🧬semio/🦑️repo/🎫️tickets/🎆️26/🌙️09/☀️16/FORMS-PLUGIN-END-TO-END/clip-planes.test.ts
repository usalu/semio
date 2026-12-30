import {test,expect} from "bun:test";
import {PerspectiveCamera,OrthographicCamera} from "three";
import {adaptiveOrbitCameraNear,worldCameraOwned,setWorldCameraOwned} from "../../../../../../../🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📷️camera-view/📏️clip-planes/🟦️.ts";
import cases from "./clip-planes.json";

test("camera near planes and explicit ownership survive actual camera updates",()=>{
  for(const row of cases)for(const camera of [new PerspectiveCamera(),new OrthographicCamera()]){
    camera.near=adaptiveOrbitCameraNear(row.distance);camera.updateProjectionMatrix();
    expect(camera.near).toBeCloseTo(row.near,8);
    expect(worldCameraOwned(camera)).toBe(false);
    setWorldCameraOwned(camera,true);expect(worldCameraOwned(camera)).toBe(true);
    setWorldCameraOwned(camera,false);expect(worldCameraOwned(camera)).toBe(false);
  }
});
