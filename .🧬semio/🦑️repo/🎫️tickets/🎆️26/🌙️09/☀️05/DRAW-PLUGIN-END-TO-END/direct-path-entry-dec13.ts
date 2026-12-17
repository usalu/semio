/** 🧪 Exercise actual staged painter against shared SVG serialization. */
import { buildScenePath } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts";
import { pathSegmentsToSvgD } from "@semio-tech/framework/2d";
(window as any).checkDirectPaths=()=>{
 const m=(x:number,y:number)=>({kind:"move",to:[x,y]});
 const l=(x:number,y:number)=>({kind:"line",to:[x,y]});
 const q={kind:"quad",ctrl:[23.123,2.2],to:[40.88,30.77]};
 const c={kind:"cubic",ctrl1:[42.3,4],ctrl2:[4,39.2],to:[10,11]};
 const arc={kind:"arc",rx:13,ry:8,rotation:30,largeArc:true,sweep:false,to:[40,30]};
 const cases:any[][]=[[m(2,3),{kind:"quad",ctrl:[23,2],to:[40,30]},{kind:"cubic",ctrl1:[42,4],ctrl2:[4,39],to:[10,11]},{kind:"close"}],[m(2,2),l(32,3),l(20,33),{kind:"close"}],[m(2,3),q,c,{kind:"close"},m(15,15),l(20,20)],[m(2,2),arc,l(2,30),{kind:"close"}],[l(3,3),l(25,20)],[m(2,2),l(NaN,4),l(20,30)],[m(2,2),{kind:"unknown"},l(20,30)],[m(1e-8,20.23),c,q,l(-1e-8,1e2)],[m(2,2),l(1e300,1),l(30,30)],[m(2,2),l(1e-320,1),l(30,30)],[m(-0,0),l(1000000,-1000000),l(30,30)],[m(2,2),l(1000001,1),l(30,30)],[m(2,2),l(1.0000000000000002,2),l(30,30)]];
 const canvas=document.createElement("canvas");canvas.width=64;canvas.height=64;const ctx=canvas.getContext("2d")!;
 function pixels(p:Path2D|null,fill:boolean){ctx.clearRect(0,0,64,64);if(p){ctx.lineWidth=2;ctx.strokeStyle="black";ctx.fillStyle="black";if(fill)ctx.fill(p,"evenodd");else ctx.stroke(p)}return ctx.getImageData(0,0,64,64).data}
 const parity=cases.map(s=>{const a=new Path2D(pathSegmentsToSvgD(s));const b=buildScenePath(s);return [false,true].every(fill=>{const x=pixels(a,fill),y=pixels(b,fill);return x.every((v,i)=>v===y[i])})});
 const points=Array.from({length:10000},(_,i)=>i===0?m(0,0):l(i%200,Math.round(Math.sin(i/17)*60+70)));
 const svg=()=>new Path2D(pathSegmentsToSvgD(points));const direct=()=>buildScenePath(points);
 function time(f:()=>unknown){const t=performance.now();for(let i=0;i<30;i++)f();return performance.now()-t};for(let i=0;i<5;i++){svg();direct()};const a=[],b=[];for(let i=0;i<9;i++){if(i%2){b.push(time(direct));a.push(time(svg))}else{a.push(time(svg));b.push(time(direct))}}a.sort((x,y)=>x-y);b.sort((x,y)=>x-y);
 return {parity,svgMedianMs:a[4],directMedianMs:b[4],heap:(performance as any).memory?.usedJSHeapSize??null};
};
