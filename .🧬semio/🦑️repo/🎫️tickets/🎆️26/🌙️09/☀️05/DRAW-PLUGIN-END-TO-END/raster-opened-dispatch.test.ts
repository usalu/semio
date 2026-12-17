/** 🧪️ Verifies the actual opened-file chunk envelope against independently decoded image bytes. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {createCanvas} from "@napi-rs/canvas";
import sharp from "sharp";
import fixture from "./viewer-mounted-raster.json";
const root=resolve(import.meta.dir,"../../../../../../..");
const path=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts");
const {dispatchOpenedFiles}=await import(path);
test("opened tiny PNG is forwarded as the exact single importImage payload",async()=>{
 const canvas=createCanvas(fixture.width,fixture.height),ctx=canvas.getContext("2d");
 ctx.fillStyle=`rgb(${fixture.color.join(",")})`;ctx.fillRect(0,0,fixture.width,fixture.height);
 const bytes=canvas.toBuffer("image/png"),dataUrl="data:image/png;base64,"+bytes.toString("base64"),calls:unknown[]=[];
 await dispatchOpenedFiles([{name:"raster-proof.png",contents:dataUrl}],"importImage",false,async(action:string,args:unknown)=>{calls.push({action,args})},undefined,undefined,{parentId:null,insertIndex:null});
 expect(calls).toHaveLength(1);
 const [{action,args}]=calls as {action:string,args:{payload:string,name:string,chunk:number,chunkCount:number,parentId:null,insertIndex:null}}[];
 expect(action).toBe("importImage");expect(args.name).toBe("raster-proof.png");expect([args.chunk,args.chunkCount]).toEqual([0,1]);expect(args.parentId).toBeNull();expect(args.insertIndex).toBeNull();expect(args.payload).toBe(dataUrl);
 const png=Buffer.from(args.payload.slice(args.payload.indexOf(",")+1),"base64");expect(png.equals(bytes)).toBe(true);
 const {data,info}=await sharp(png).ensureAlpha().raw().toBuffer({resolveWithObject:true});expect([info.width,info.height,info.channels]).toEqual([fixture.width,fixture.height,4]);
 for(let offset=0;offset<data.length;offset+=4)expect(Array.from(data.subarray(offset,offset+4))).toEqual([...fixture.color,255]);
});
