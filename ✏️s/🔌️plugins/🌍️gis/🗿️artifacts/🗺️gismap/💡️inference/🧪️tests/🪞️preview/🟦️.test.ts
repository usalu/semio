import {test} from "bun:test";
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {parseGisMapInferencePreviewV1,projectGisMapInferencePreviewOverlayV1} from "../../🧬️schema/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("Map inference preview preserves the bounds aspect ratio inside the panel",()=>{
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I","-c","from fractions import Fraction\nimport json, sys\nf=json.load(sys.stdin)\npoints=[]\nfor case in f[\"cases\"]:\n    west,south,east,north=map(Fraction,case[\"bounds\"])\n    if west > east or south > north:\n        points.append(None)\n        continue\n    center_x=(west+east)/2\n    center_y=(north+south)/2\n    scale=100/(max(east-west,north-south) or 1)\n    ring=[(west,south),(east,south),(east,north),(west,north),(west,south)]\n    points.append([[float(50+(x-center_x)*scale),float(50+(center_y-y)*scale)] for x,y in ring])\nprint(json.dumps(points))\n"],{input:JSON.stringify(fixture),encoding:"utf8",timeout:5000});
 assert.ifError(oracle.error);
 assert.equal(oracle.status,0,oracle.stderr);
 const points=JSON.parse(oracle.stdout) as (number[][]|null)[];
 for(const [index,row] of fixture.cases.entries()){
  const [west,south,east,north]=row.bounds;
  const raw={schema:"semio.hub.gis-map-inference-preview/v1",jobId:fixture.jobId,proposalHash:fixture.proposalHash,regionId:"inference-"+fixture.jobId,ring:[[west,south],[east,south],[east,north],[west,north],[west,south]]};
  const expected=points[index];
  assert.equal(expected!==null,row.valid,row.name);
  if(!expected){assert.throws(()=>parseGisMapInferencePreviewV1(raw),undefined,row.name);continue;}
  const overlay=projectGisMapInferencePreviewOverlayV1(parseGisMapInferencePreviewV1(raw));
  assert.equal(overlay.regionId,raw.regionId,row.name);
  assert.equal(overlay.viewBox,"0 0 100 100",row.name);
  const point=expected[0]!;
  if(expected.every(([x,y])=>x===point[0]&&y===point[1])){
   assert.deepEqual(overlay.point,point,row.name);
   continue;
  }
  assert.equal(overlay.point,undefined,row.name);
  assert.match(overlay.path,/^M [^MLZ]+(?: L [^MLZ]+){4} Z$/u,row.name);
  const corners=overlay.path.slice(2,-2).split(" L ").map(corner=>corner.trim().split(" ").map(Number));
  for(const [corner,wanted] of expected.entries())for(const axis of [0,1]){
   const actual=corners[corner]![axis]!;
   assert(Number.isFinite(actual)&&actual>=0&&actual<=100&&Math.abs(actual-wanted[axis]!)<1e-12,row.name+" corner "+corner+" axis "+axis);
  }
 }
});
