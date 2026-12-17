import assert from "node:assert/strict";
import {Vector2,Box2} from "three";
const {cases}=await Bun.file(import.meta.dir+"/orbital-sander-supported.json").json(),base=(await Bun.file(import.meta.dir+"/orbital-sander-raster.json").json()).cases[0],row=cases[0],h=row.hold,t=base.tool;
const stock=new Box2(new Vector2(...base.stock[0].slice(0,2)),new Vector2(...base.stock[1].slice(0,2))),a=new Vector2(...h.centers[0]),b=new Vector2(...h.centers[1]);
assert(a.distanceTo(b)>2*h.cupRadius);for(const center of [a,b])for(let i=0;i<64;i++){let angle=i*Math.PI/32;assert(stock.containsPoint(center.clone().add(new Vector2(Math.cos(angle),Math.sin(angle)).multiplyScalar(h.cupRadius))));}
let hold=2*Math.PI*h.cupRadius**2*h.pressureDelta;assert((hold-h.upwardLoad*h.safetyFactor)*h.friction>h.lateralLoad*h.safetyFactor&&hold>h.upwardLoad*h.safetyFactor);
let r=t.padRadius+t.orbitRadius+1e-9,region=stock.clone().expandByScalar(-r);for(const corner of [region.min,new Vector2(region.min.x,region.max.y),region.max,new Vector2(region.max.x,region.min.y)])for(let i=0;i<128;i++){let angle=i*Math.PI/64;assert(stock.containsPoint(corner.clone().add(new Vector2(Math.cos(angle),Math.sin(angle)).multiplyScalar(t.padRadius+t.orbitRadius))));}
console.log("Three.js independently checked supported pad envelope and two-cup load margins");
