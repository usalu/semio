import { expect, test } from "bun:test";
import { launchChromium } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️";

test("certified GLB edges reach the browser drawing port", async () => {
  const positions = Buffer.from(Float32Array.from([-3,-2,0,3,-2,0,0,2,0]).buffer);
  const indices = Buffer.from(Uint32Array.from([0,1,2]).buffer);
  const payload = Buffer.from(JSON.stringify({version:1,edges:[{id:"base",curve:{kind:"line",origin:[-3,-2,0],direction:[6,0,0],range:[0,1]},layer:"Trim"}]}));
  const length = positions.length + indices.length + payload.length;
  const json = {asset:{version:"2.0"},scene:0,scenes:[{nodes:[0]}],nodes:[{mesh:0}],meshes:[{primitives:[{attributes:{POSITION:0},indices:1}]}],buffers:[{byteLength:length}],bufferViews:[{buffer:0,byteOffset:0,byteLength:positions.length},{buffer:0,byteOffset:positions.length,byteLength:indices.length},{buffer:0,byteOffset:positions.length+indices.length,byteLength:payload.length}],accessors:[{bufferView:0,componentType:5126,count:3,type:"VEC3",min:[-3,-2,0],max:[3,2,0]},{bufferView:1,componentType:5125,count:3,type:"SCALAR"}],extensionsUsed:["SEMIO_brep"],extensions:{SEMIO_brep:{bufferView:2}}};
  const pad=(b:Buffer,fill:number)=>Buffer.concat([b,Buffer.alloc((4-b.length%4)%4,fill)]);
  const text=pad(Buffer.from(JSON.stringify(json)),32), data=pad(Buffer.concat([positions,indices,payload]),0);
  const words=(values:number[])=>Buffer.from(Uint32Array.from(values).buffer);
  const glb=Buffer.concat([words([0x46546c67,2,28+text.length+data.length,text.length,0x4e4f534a]),text,words([data.length,0x004e4942]),data]);
  const built=await Bun.build({entrypoints:["/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🤝️raster-agreement/🌐️entry.ts"],target:"browser",external:["pdfjs-dist/build/pdf.worker.min.mjs?url"],define:{"process.env.NODE_ENV":JSON.stringify("production")}});
  if(!built.success) throw new AggregateError(built.logs);
  const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(req){const p=new URL(req.url).pathname;return p==="/entry.js"?new Response(built.outputs[0],{headers:{"content-type":"text/javascript"}}):p==="/model.glb"?new Response(glb):new Response("<!doctype html>",{headers:{"content-type":"text/html"}})}});
  const browser=await launchChromium({});
  try { const page=await browser.newPage(); await page.goto(server.url.href); const actual=await page.evaluate(async()=>{const {iconRenderPort}=await import("/entry.js" as string);const result=await iconRenderPort.render({assetUrl:"/model.glb",format:"svg",width:240,height:200,camera:{projection:"orthographic",position:[0,-5,0],target:[0,0,0],up:[0,0,1],zoom:20},drawing:{fill:false,background:false,layerMappings:[{source:"Trim",color:"#ff0000"}]}});const svg=new DOMParser().parseFromString(result.svgMarkup,"image/svg+xml");return svg.querySelector('#visible-lines [data-layer="Trim"] path')?.getAttribute("d");}); expect(actual).toBeTruthy(); const points=[...actual!.matchAll(/(-?[\d.]+),(-?[\d.]+)/g)].map(m=>[Number(m[1]),Number(m[2])]).sort((a,b)=>a[0]!-b[0]!);expect(points).toEqual([[-60,40],[60,40]]); } finally {await browser.close();await server.stop(true);}
},120000);
