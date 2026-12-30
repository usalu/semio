import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";

test("GLB instance alpha blends pixels and remains ray pickable", async () => {
  const component=resolve(import.meta.dir,"../../🧩️glb-surface/🟦️.tsx");
  const source=`import * as THREE from "three";
import {cloneWorldGlbSurface} from ${JSON.stringify(component)};
const renderer=new THREE.WebGLRenderer({preserveDrawingBuffer:true,antialias:false});renderer.setSize(64,64);renderer.setPixelRatio(1);document.body.appendChild(renderer.domElement);
const scene=new THREE.Scene();scene.background=new THREE.Color("#0000ff");const camera=new THREE.OrthographicCamera(-1,1,1,-1,.1,10);camera.position.z=3;camera.lookAt(0,0,0);scene.add(new THREE.AmbientLight(0xffffff,1));
const source=new THREE.Group();source.add(new THREE.Mesh(new THREE.PlaneGeometry(2,2),new THREE.MeshStandardMaterial({color:"#ff0000",roughness:1,metalness:0})));
window.sample=(opacity)=>{const copy=cloneWorldGlbSurface(source,"neutral",{meshColor:"#fff",emissiveIntensity:0,opacity});scene.add(copy);renderer.render(scene,camera);const pixel=new Uint8Array(4);const gl=renderer.getContext();gl.readPixels(32,32,1,1,gl.RGBA,gl.UNSIGNED_BYTE,pixel);copy.updateMatrixWorld(true);const ray=new THREE.Raycaster(new THREE.Vector3(0,0,3),new THREE.Vector3(0,0,-1));const hits=ray.intersectObject(copy,true).length;scene.remove(copy);return {pixel:Array.from(pixel),hits};};`;
  const build=await Bun.build({entrypoints:["opacity-entry"],target:"browser",format:"esm",define:{"import.meta.vitest":"undefined"},plugins:[{name:"opacity-pixel",setup(builder){
    builder.onResolve({filter:/\?url$/},()=>({path:"data:text/javascript,",external:true}));
    builder.onResolve({filter:/^opacity-entry$/},()=>({path:"opacity-entry",namespace:"opacity-pixel"}));
    builder.onLoad({filter:/.*/,namespace:"opacity-pixel"},()=>({contents:source,loader:"tsx",resolveDir:import.meta.dir}));
  }}]});
  expect(build.success,build.logs.map(String).join("\n")).toBe(true);
  const browser=await launchChromium({args:["--ignore-gpu-blocklist"]});
  try {
    const page=await browser.newPage({viewport:{width:64,height:64},deviceScaleFactor:1});
    await page.setContent('<style>html,body{margin:0}</style>'); await page.addScriptTag({type:"module",content:await build.outputs[0]!.text()});
    const opaque=await page.evaluate(()=>(globalThis as any).sample(1)); const translucent=await page.evaluate(()=>(globalThis as any).sample(.35));
    expect(opaque.pixel[0]).toBeGreaterThan(opaque.pixel[2]); expect(translucent.pixel[0]).toBeGreaterThan(0); expect(translucent.pixel[2]).toBeGreaterThan(opaque.pixel[2]);
    expect(opaque.hits).toBeGreaterThan(0); expect(translucent.hits).toBeGreaterThan(0);
  } finally {await browser.close();}
},120000);
