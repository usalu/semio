import assert from "node:assert/strict";
import {Matrix4,Vector3} from "three";
import {readFileSync} from "node:fs";
const base="✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️scene/🧵️drawing/";
const rows=JSON.parse(readFileSync(base+"🧪️tests/🧫️fixtures/affine-inverse.json","utf8")).cases;
for(const r of rows.filter(x=>!x.extreme)){const [xx,xy,yx,yy,dx,dy]=r.matrix;const m=new Matrix4().set(xx,xy,0,dx,yx,yy,0,dy,0,0,1,0,0,0,0,1);if(r.source===null){assert.equal(m.determinant(),0);continue}const p=new Vector3(...r.world,0).applyMatrix4(m.invert());assert.ok(Math.abs(p.x-r.source[0])<1e-12,r.id);assert.ok(Math.abs(p.y-r.source[1])<1e-12,r.id)}
const source=readFileSync(base+"📐️geometry/🦀️.rs","utf8");assert.ok(source.includes("pub fn unmap"));console.log("Three.js inverse cases and owner source passed");
