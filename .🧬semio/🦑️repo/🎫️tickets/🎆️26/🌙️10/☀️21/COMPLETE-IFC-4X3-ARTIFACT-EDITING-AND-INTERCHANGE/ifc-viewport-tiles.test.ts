/** 🧪 Checks device-pixel partition and painter order at retina viewport boundaries. */
import {expect,test} from "bun:test";
import {makeViewportTiles,prepareViewportTilePlans} from "./ifc-viewport-tiles.ts";
import type {GpuFacePass} from "./ifc-mixed-gpu-face-plan.ts";

test("a retina viewport is partitioned into disjoint exact device-pixel tiles",()=>{
 const tiles=makeViewportTiles(2560,1800)!;
 const expected=[[0,0,1024,1024],[1024,0,1024,1024],[2048,0,512,1024],[0,1024,1024,776],[1024,1024,1024,776],[2048,1024,512,776]];
 expect(tiles.map(tile=>[tile.left,tile.top,tile.width,tile.height])).toEqual(expected);
 expect(tiles.reduce((area,tile)=>area+tile.width*tile.height,0)).toBe(2560*1800);
 expect(makeViewportTiles(1280,900)).toHaveLength(1);
 expect(makeViewportTiles(4096,4096)).toBeUndefined();
 expect(makeViewportTiles(2560.5,1800)).toBeUndefined();
});

test("tiles preserve ownership and ordering of crossing, local and invisible strokes",()=>{
 const image={width:2,height:2},front=[[1010,10],[1050,10],[1010,50]] as const,local=[[1030,20],[1040,20],[1030,30]] as const;
 const pass:GpuFacePass<typeof image>={commands:[
  {kind:"texture",points:front,uv:[[-2,1],[4,1],[-2,7]],address:"repeat",image,opacity:1},
  {kind:"fill",triangles:[local],rgba:[0,0,0,255]},
  {kind:"selection",triangles:[[[3000,0],[3010,0],[3000,10]]],rgba:[255,255,255,128]},
 ],picks:[]};
 const job=prepareViewportTilePlans(pass,makeViewportTiles(2560,1800)!);
 let step=job.next();while(!step.done)step=job.next();
 expect(step.value?.[0]?.pass.commands.map(item=>item.kind)).toEqual(["texture"]);
 const right=step.value?.[1]?.pass.commands;
 expect(right?.map(item=>item.kind)).toEqual(["texture","fill"]);
 const placed=right?.[0];
 expect(placed?.kind==="texture"&&placed.points).toEqual([[-14,10],[26,10],[-14,50]]);
 expect(placed?.kind==="texture"&&placed.uv).toEqual(pass.commands[0]!.kind==="texture"&&pass.commands[0]!.uv);
 expect(step.value?.slice(2).every(item=>item.pass.commands.length===0)).toBe(true);
});
