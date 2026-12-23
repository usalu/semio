/** 🔮️ Region offset fixtures validated by polygon clipping (merged input) and the SVG stroker (grown and shrunk area). */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import pc from "polygon-clipping";
import sharp from "sharp";
import schema from "../🧬️schema/🔣️.json";
import fixtures from "./🧫️fixtures/🔮️offset-oracle/🔣️.json";

type Point=[number,number];
type Join={kind:string;limit?:number;tolerance?:number};
type Case={name:string;regions:{outer:Point[];holes:Point[][]}[];distance:number;join:Join;expected?:{regions:number;holes:number;area:number;tolerance:number};inside?:Point[];outside?:Point[];refusal?:{code:string}};

test("offset cases match their schema",()=>{expect(new Ajv({strict:false}).validate(schema,fixtures)).toBe(true);});

for(const row of fixtures.cases as unknown as Case[])if(row.expected)test(row.name,async()=>{
 const closed=(ring:Point[]):Point[]=>[...ring,ring[0]!],inputs=row.regions.map(region=>[closed(region.outer),...region.holes.map(closed)]);
 const merged=pc.union(inputs[0]!,...inputs.slice(1)),d=Math.abs(row.distance),grow=row.distance>0,reach=d*(row.join.kind==="miter"?row.join.limit!:1);
 const points=merged.flat(2),left=Math.min(...points.map(p=>p[0]))-reach-1,top=Math.min(...points.map(p=>p[1]))-reach-1,width=Math.max(...points.map(p=>p[0]))+reach+1-left,height=Math.max(...points.map(p=>p[1]))+reach+1-top,scale=2000/Math.max(width,height),columns=Math.ceil(width*scale),rows=Math.ceil(height*scale);
 const path=merged.flatMap(polygon=>polygon.map(ring=>"M"+ring.map(p=>p.join(" ")).join(" L")+" Z")).join(" ");
 const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="${columns}" height="${rows}" viewBox="${left} ${top} ${columns/scale} ${rows/scale}"><rect x="${left}" y="${top}" width="${columns/scale}" height="${rows/scale}" fill="white"/><path d="${path}" fill="black" stroke="${grow?"black":"white"}" stroke-width="${2*d}" stroke-linejoin="${row.join.kind}" stroke-miterlimit="${row.join.limit??4}"/></svg>`;
 const {data,info}=await sharp(Buffer.from(svg),{limitInputPixels:false}).removeAlpha().raw().toBuffer({resolveWithObject:true});
 let covered=0;for(let at=0;at<data.length;at+=info.channels)covered+=(255-data[at]!)/255;
 expect(Math.abs(covered/(scale*scale)-row.expected!.area)).toBeLessThanOrEqual(Math.max(row.expected!.tolerance,row.expected!.area*.004));
 const dark=(p:Point)=>data[(Math.floor((p[1]-top)*scale)*info.width+Math.floor((p[0]-left)*scale))*info.channels]!<128;
 for(const p of row.inside!)expect({p,inside:dark(p)}).toEqual({p,inside:true});
 for(const p of row.outside!)expect({p,inside:dark(p)}).toEqual({p,inside:false});
});
