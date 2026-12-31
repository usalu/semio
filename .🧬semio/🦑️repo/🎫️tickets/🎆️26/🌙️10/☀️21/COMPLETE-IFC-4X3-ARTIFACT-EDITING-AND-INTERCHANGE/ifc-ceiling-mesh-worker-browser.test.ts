/** 📐 Validates the actual earlier-edition worker mesh against the authored ceiling envelope. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import witness from "./ifc-earlier-curved-ceiling-cases.json";

type Point=readonly [number,number,number];
const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const base=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

const subtract=(a:Point,b:Point):Point=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const determinant=(a:Point,b:Point,c:Point)=>(
  a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0])
);

for(const example of witness.cases)test(example.schema+" packaged preview is a watertight sampled ceiling with exact IFC export",async()=>{
  const input=await readFile(resolve(base,example.file));
  expect(createHash("sha256").update(input).digest("hex")).toBe(example.sha256);
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage();
    await page.goto(origin);
    const result=await page.evaluate(async({edition,product,source})=>{
      const worker=new Worker("./edition-worker.js",{type:"module"});
      const request=(data:unknown)=>new Promise<any>((resolve,reject)=>{
        const timer=setTimeout(()=>reject(Error("IFC worker timeout")),15000);
        worker.onerror=event=>{clearTimeout(timer);reject(Error(event.message));};
        worker.onmessage=event=>{
          if(event.data.kind==="progress")return;
          clearTimeout(timer);
          if(event.data.kind==="error")reject(Error(event.data.message));
          else resolve(event.data);
        };
        worker.postMessage(data);
      });
      try{
        const open=await request({kind:"open",edition,source:new Blob([new Uint8Array(source)]),preview:true,replay:[]});
        const retained=open.preview?.meshes?.filter((mesh:any)=>mesh.productId===BigInt(product))??[];
        const exported=await request({kind:"export",revision:open.state.revision});
        return {unit:open.preview?.metresPerUnit,meshes:retained,bytes:Array.from(new Uint8Array(await exported.file.arrayBuffer()))};
      }finally{worker.terminate();}
    },{edition:example.schema,product:example.product,source:[...input]});
    expect(Buffer.from(result.bytes)).toEqual(input);
    expect(result.unit).toBe(1);
    expect(result.meshes).toHaveLength(1);
    const mesh=result.meshes[0] as {positions:Point[];indices:number[]};
    expect(mesh.indices.length%3).toBe(0);
    expect(mesh.indices.length/3).toBeGreaterThan(100);
    const anchor=mesh.positions[0]!;
    const edges=new Map<string,{count:number;direction:number}>();
    let volume=0;
    for(let i=0;i<mesh.indices.length;i+=3){
      const ids=mesh.indices.slice(i,i+3);
      expect(ids.every(id=>Number.isSafeInteger(id)&&id>=0&&id<mesh.positions.length)).toBe(true);
      const points=ids.map(id=>mesh.positions[id]!);
      const labels=points.map(point=>point.map(coord=>Math.round(coord*1e8)).join(","));
      expect(new Set(labels).size).toBe(3);
      for(let k=0;k<3;k++){
        const a=labels[k]!,b=labels[(k+1)%3]!,forward=a<b;
        const key=forward?a+"/"+b:b+"/"+a;
        const incidence=edges.get(key)??{count:0,direction:0};
        incidence.count++;
        incidence.direction+=forward?1:-1;
        edges.set(key,incidence);
      }
      volume+=determinant(subtract(points[0]!,anchor),subtract(points[1]!,anchor),subtract(points[2]!,anchor))/6;
    }
    const bounds=[0,1,2].map(axis=>[Math.min(...mesh.positions.map(point=>point[axis]!)),Math.max(...mesh.positions.map(point=>point[axis]!))]);
    console.log(JSON.stringify({edition:example.schema,product:example.product,triangles:mesh.indices.length/3,bounds,volume}));
    const exact=(16+1.75*Math.PI)*0.0625;
    expect(volume).toBeGreaterThan(exact*0.995);
    expect(volume).toBeLessThanOrEqual(exact);
    expect([...edges.values()].every(edge=>edge.count===2&&edge.direction===0)).toBe(true);
    expect(bounds).toEqual([[0,6],[0,4],[7.9875,8.05]]);
  }finally{
    await browser.close();
    await closeStaticSite(server);
  }
},60000);
