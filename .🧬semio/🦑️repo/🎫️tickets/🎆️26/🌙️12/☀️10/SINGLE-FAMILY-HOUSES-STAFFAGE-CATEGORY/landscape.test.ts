import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { Triangle, Vector3, Matrix4 } from "three";
import { sceneOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🧊️model/🔦️scene/🟦️.ts";
import { houseGardenSeason } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { withHouseLandscape, skylineOf } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🏞️landscape/🟦️.ts";
import { withHouseContext, houseContextTag, withHouseStyle } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { evaluate } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { worldSolids } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { getHouseSite, houseViewVector } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🏞️house-landscape/🔣️.json";
import relief from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🏞️landscape/🔣️relief.json";

test("daily canopy volume",()=>{
  const {house:id, groups, volumeFractions} = fixture.canopy;
  const site = getHouseSite(id)!;
  const base = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/"+id+"/🔣️.json","utf8")).asset;
  const stages = new Map<number,ReturnType<typeof houseGardenSeason>>();
  for(let day=1;day<=365 && stages.size<volumeFractions.length;day++) {
    const season = houseGardenSeason(site, day);
    stages.set(season.plants.get("tree")!.foliage, season);
  }
  const crowns = (fraction: number) => {
    expect(stages.has(fraction)).toBeTrue();
    const local=withHouseContext(base,4,"walk","clear",stages.get(fraction));
    return withHouseLandscape(local).asset.volumes[50].body.filter(s=>s.material==="landscape-leaf");
  };
  const full = crowns(1);
  expect(full.length).toBe(groups);
  for(const fraction of volumeFractions) {
    const current=crowns(fraction);
    expect(current.length).toBe(fraction ? groups : 0);
    for (const [i, crown] of current.entries()){
      const mature = full[i];
      expect(crown.transform.translation).toEqual(mature.transform.translation);
      const ratio = new Matrix4().makeScale(...crown.radii).determinant() / new Matrix4().makeScale(...mature.radii).determinant();
      expect(ratio).toBeCloseTo(fraction,7);
    }
  }
});

for(const [id,kind,x,z,y] of fixture.sites) test(id,()=>{
  const base=JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/"+id+"/🔣️.json","utf8")).asset;
  const site=getHouseSite(id), [fx,fz]=houseViewVector(site);
  const local=withHouseContext(base,7);
  const overview=withHouseLandscape(local).asset;
  const {asset}=withHouseLandscape(local,undefined,true);
  expect(houseContextTag(overview)).toEndWith("-landscape");
  expect(houseContextTag(asset)).toEndWith("-outlook");
  expect(overview.volumes[50].body.some(s=>s.material==="landscape-relief")).toBeFalse();
  expect(overview.volumes[50].body.length).toBeLessThan(asset.volumes[50].body.length);
  expect(houseContextTag(asset)).not.toBe(houseContextTag(local));
  expect(houseContextTag(local)).not.toBe(houseContextTag(withHouseContext(base,1)));
  expect(asset.representations).toBe(local.representations);
  expect(asset.thermal).toBe(local.thermal);
  const view=asset.volumes[50], source=local.volumes[50];
  expect(view.thermal).toBe(source.thermal);
  expect(view.structure).toBe(source.structure);
  const beyond=view.body.slice(source.body.length);
  const subset={...asset, volumes:{...asset.volumes,50:{...view,body:beyond}}};
  const state=evaluate(asset,{kind:"pose",pose:asset.presentation.defaultPose},{kind:"scale",scale:{denominator:500}});
  const meshes=worldSolids(subset,state.bones,50,"body");
  for(const corridor of fixture.viewCorridors.filter(v=>v.house===id)){
    const [x,y,z]=corridor.eye;
    const beds = source.body.filter(s=>s.id.startsWith("garden-"));
    const planting = worldSolids({...asset,volumes:{...asset.volumes,50:{...view,body:beds}}},state.bones,50,"body");
    const scene=sceneOf([...planting,...meshes.filter(s=>s.material!=="landscape-relief")]);
    for (const pitch of [0,-5]) for(let yaw=-corridor.halfAngle;yaw<=corridor.halfAngle;yaw++){
      const d = corridor.rangeM, u=Math.tan(yaw*Math.PI/180);
      const spans=scene.spans(corridor.eye,[x+d*(fx-u*fz),y+d*Math.tan(pitch*Math.PI/180),z+d*(fz+u*fx)]);
      expect(spans.map(s=>s.solid.id)).toEqual([]);
    }
  }
  expect(meshes.length).toBe(beyond.length);
  for(const mesh of meshes) expect(mesh.positions.every(Number.isFinite)&&mesh.indices.length>0).toBe(true);
  const {style}=JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🎭️styles/retro/🔣️.json","utf8"));
  const {rendition}=JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/"+id+"/🎭️styles/retro/🔣️.json","utf8"));
  const styled=withHouseStyle(local,{style,rendition});
  const landscape=withHouseLandscape(local,styled,true);
  expect(landscape.styling.rendition.representations).toBe(styled.rendition.representations);
  const extra=landscape.styling.rendition.volumes[50].body.slice(styled.rendition.volumes[50].body.length);
  expect(extra.length).toBe(beyond.length);
  expect(extra.every(s=>!!style.swatches[s.swatch])).toBe(true);
  expect(beyond.length).toBeLessThanOrEqual(fixture.maxSolids);
  expect(beyond.some(s=>s.id.startsWith("landscape-"+kind))).toBe(true);
  for (const s of beyond){
    expect(asset.materials.some(m=>m.id===s.material)).toBe(true);
    if(s.kind!=="polyhedron")continue;
    const vertices=s.vertices.map(([a,b,c])=>new Vector3(a,b,c));
    const forward=new Vector3(fx,0,fz);
    expect(Math.min(...vertices.map(v=>v.clone().sub(new Vector3(x,y,z)).dot(forward)))).toBeGreaterThan(-1e-5);
    let volume=0;
    for(const [a,b,c] of s.triangles){
      const face=new Triangle(vertices[a],vertices[b],vertices[c]);
      expect(face.getArea()).toBeGreaterThan(1e-8);
      volume+=face.a.dot(face.b.clone().cross(face.c))/6;
    }
    expect(volume).toBeGreaterThan(0);
  }
  const data=relief[id],skyline=skylineOf(data,site.viewAzimuth);
  const ridges=beyond.filter(s=>s.material==="landscape-relief");
  if(kind==="bay"){
    const { levelM, distanceM }=fixture.bay;
    const sea=beyond.filter(s=>s.material==="landscape-water");
    expect(sea).toHaveLength(1);
    expect(beyond.some(s=>s.material==="landscape-plain")).toBeFalse();
    const surface=sea[0].vertices.slice(0,sea[0].vertices.length/2);
    expect(surface.every(v=>v[1]===levelM)).toBeTrue();
    const beach=beyond.find(s=>s.material==="landscape-earth");
    expect(surface.slice(0,surface.length/2)).toEqual(beach.vertices.slice(beach.vertices.length/4,beach.vertices.length/2));
    for (const ridge of ridges) for (const v of ridge.vertices.slice(0,2)) {
      expect(surface).toContainEqual(v);
      const offset=new Vector3(...v).sub(new Vector3(...site.outlook.eye));
      expect(Math.hypot(offset.x,offset.z)).toBeCloseTo(distanceM,6);
      expect(offset.y/Math.hypot(offset.x,offset.z)).toBeCloseTo((levelM-site.outlook.eye[1])/distanceM,7);
    }
  }
  if(kind==="meadow"){
    const fill=beyond.filter(s=>s.material==="landscape-plain");
    expect(fill.length).toBe(ridges.length);
    for (const piece of fill) {
      expect(piece.kind).toBe("polyhedron");
      for (const [a,b,c] of piece.vertices.slice(2,4)){
        const [u,h,w]=site.outlook.eye;
        const distance=(h)*Math.hypot(a-u,c-w)/(h-b);
        expect(distance).toBeCloseTo(100,6);
      }
    }
  }
  expect(ridges.length).toBe(skyline.slice(1).filter((v,i)=>v.slope!==null && skyline[i].slope!==null).length);
  const eye=new Vector3(...site.outlook.eye);
  for(const ridge of ridges){
    expect(ridge.kind).toBe("polyhedron");
    for (const vertex of ridge.vertices.slice(2,4)){
      const v=new Vector3(...vertex).sub(eye);
      const bearing=Math.atan2(-fz*v.x+fx*v.z,fx*v.x+fz*v.z)*180/Math.PI;
      const sample=skyline.find(s=>Math.abs(s.angle-bearing)<1e-5);
      expect(v.y/Math.hypot(v.x,v.z)).toBeCloseTo(sample.slope,7);
    }
  }
  for(const [i,angle] of fixture.sectorsDeg.entries()){
    const sector=data.bearings.findIndex(v=>Math.abs((v-site.viewAzimuth-angle+540)%360-180)<1e-5);
    const slopes=data.elevationM[sector].flatMap((height,j)=>height===null?[]:[Math.atan2(height-data.originM,data.distancesM[j])]);
    if(slopes.length) expect(Math.atan(skyline[i].slope)).toBeCloseTo(Math.max(...slopes),7);
    else expect(skyline[i].slope).toBeNull();
  }
});
