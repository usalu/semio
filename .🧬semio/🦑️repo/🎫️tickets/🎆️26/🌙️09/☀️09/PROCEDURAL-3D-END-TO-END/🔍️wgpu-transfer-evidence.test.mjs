import { test } from "node:test";
import assert from "node:assert/strict";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { stlEvidence, wgpuTransferEvidence } from "./🔍️wgpu-transfer-evidence.mjs";

test("exported STL geometry agrees with Three.js and rejects incomplete or degenerate facets", () => {
  const text="solid test\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 2 0 0\nvertex 0 3 0\nendloop\nendfacet\nendsolid test\n";
  const bytes=new TextEncoder().encode(text), expected={min:[0,0,0],max:[2,3,0]};
  const geometry=new STLLoader().parse(bytes.buffer); geometry.computeBoundingBox();
  assert.deepEqual(stlEvidence(bytes,expected,0).bounds,{min:geometry.boundingBox.min.toArray(),max:geometry.boundingBox.max.toArray()});
  for(const broken of [text.replace("endfacet", ""),text.replace("vertex 0 3 0", "vertex 1 0 0"),text.replace("vertex 2 0 0", "vertex NaN 0 0")]) assert.throws(()=>stlEvidence(new TextEncoder().encode(broken),expected,0));
  assert.throws(()=>stlEvidence(bytes,{min:[0,0,0],max:[1,3,0]},0));
});

test("transfer gate rejects stale, mismatched and partial evidence", () => {
  const expected={id:"run",pid:1,port:6118,after:90,logPath:"/log",origin:"http://127.0.0.1:6118",url:"http://127.0.0.1:6118/?plugin=generation3d&example=hexagonal-mushroom-column",selected:{process:{pid:1,startMs:91},receiptHash:"r",witnessHash:"w"},started:100};
  const detail={source:{ok:true},export:{bytes:100,facets:1},import:{picker:true,geometry:{ok:true},graph:true,surfaceDrawn:true,importedMeshDrawn:null},reload:{booted:true,geometry:{ok:true},graph:true,surfaceDrawn:true,importedMeshDrawn:null}};
  const valid={expected,actual:structuredClone(expected),result:{url:expected.url,ok:true,errors:[],detail},modified:110,now:120};
  assert.equal(wgpuTransferEvidence(valid),true);
  for(const bad of [{...valid,modified:99},{...valid,modified:121},{...valid,actual:{...expected,pid:2}},{...valid,actual:{...expected,selected:{...expected.selected,witnessHash:"old"}}},{...valid,result:{...valid.result,url:"old"}},{...valid,result:{...valid.result,errors:["error"]}}]) assert.equal(wgpuTransferEvidence(bad),false);
  for(const key of ["source","export","import","reload"]) assert.equal(wgpuTransferEvidence({...valid,result:{...valid.result,detail:{...detail,[key]:null}}}),false);
  for(const key of ["picker","graph","surfaceDrawn","geometry"]) assert.equal(wgpuTransferEvidence({...valid,result:{...valid.result,detail:{...detail,import:{...detail.import,[key]:false}}}}),false);
  for(const key of ["booted","graph","surfaceDrawn","geometry"]) assert.equal(wgpuTransferEvidence({...valid,result:{...valid.result,detail:{...detail,reload:{...detail.reload,[key]:false}}}}),false);
  for(const stage of ["import","reload"]) assert.equal(wgpuTransferEvidence({...valid,result:{...valid.result,detail:{...detail,[stage]:{...detail[stage],importedMeshDrawn:true}}}}),false);
});
