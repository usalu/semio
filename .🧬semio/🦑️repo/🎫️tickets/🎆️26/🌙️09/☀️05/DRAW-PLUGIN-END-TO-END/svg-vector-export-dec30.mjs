import assert from "node:assert/strict";
import { JSDOM } from "jsdom";
import sharp from "sharp";

/** 🧭️ Verifies structural vector output and independently rasterizes the synthetic filled-square fixture. */
export async function svgVectorOracleV1(value,spec){
 const bytes=Buffer.from(value);assert(bytes.length>0&&bytes.length<=8*1024*1024,"SVG export size invalid");
 const source=new TextDecoder("utf-8",{fatal:true}).decode(bytes);assert(!/<!DOCTYPE|<\?xml-stylesheet/iu.test(source),"SVG raster or active content refused");
 const doc=new JSDOM(source,{contentType:"image/svg+xml"}).window.document,root=doc.documentElement;
 assert(root.localName==="svg"&&root.namespaceURI==="http://www.w3.org/2000/svg","SVG root required");
 assert.equal(doc.querySelectorAll("image,script,foreignObject").length,0,"SVG raster or active content refused");
 for(const element of doc.querySelectorAll("*"))for(const attr of element.attributes)if(attr.localName==="href")assert(attr.value.startsWith("#"),"SVG raster or active external reference refused");
 const vectors=doc.querySelectorAll("path,rect,circle,ellipse,line,polyline,polygon").length;assert(vectors>0,"SVG vector geometry required");
 const image=sharp(bytes,{limitInputPixels:spec.maxPixels}),meta=await image.metadata();
 assert(meta.width&&meta.height&&meta.width*meta.height<=spec.maxPixels,"SVG raster dimensions out of bounds");
 const {data,info}=await image.ensureAlpha().raw().toBuffer({resolveWithObject:true});assert.equal(info.channels,4);
 let count=0,left=info.width,top=info.height,right=-1,bottom=-1;
 for(let i=0;i<data.length;i+=4){if(data[i+3]<240||!spec.color.every((v,c)=>Math.abs(data[i+c]-v)<=spec.tolerance))continue;const pixel=i/4,x=pixel%info.width,y=Math.floor(pixel/info.width);count++;left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);}
 assert(count>=spec.minimumPixels,"SVG colored pixels missing");const width=right-left+1,height=bottom-top+1,fill=count/(width*height);
 assert(Math.abs(width-height)/Math.max(width,height)<=spec.aspectTolerance&&fill>=spec.minimumFill,"SVG synthetic filled square differs");
 const view=root.getAttribute("viewBox"),box=view?view.trim().split(/[\s,]+/u).map(Number):[0,0,info.width,info.height];
 assert(box.length===4&&box.every(Number.isFinite)&&box[2]>0&&box[3]>0,"SVG viewport invalid");
 root.setAttribute("viewBox",`${box[0]-box[2]} ${box[1]-box[3]} ${box[2]*3} ${box[3]*3}`);
 root.setAttribute("width",String(info.width*3));root.setAttribute("height",String(info.height*3));
 const expanded=await sharp(Buffer.from(root.outerHTML),{limitInputPixels:spec.maxPixels*9}).ensureAlpha().raw().toBuffer();
 let whole=0;for(let i=0;i<expanded.length;i+=4)if(expanded[i+3]>=240&&spec.color.every((v,c)=>Math.abs(expanded[i+c]-v)<=spec.tolerance))whole++;
 assert.equal(count,whole,"SVG synthetic square clipped by viewport");
 return {vectors,width:info.width,height:info.height,coloredPixels:count,bounds:{left,top,width,height},fill};
}
