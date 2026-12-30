import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium } from "playwright";
const bundle=await Bun.build({entrypoints:["texture-recovery-entry"],target:"browser",plugins:[{name:"texture-recovery",setup(builder){builder.onResolve({filter:/^texture-recovery-entry$/},({path})=>({path,namespace:"entry"}));builder.onLoad({filter:/.*/,namespace:"entry"},()=>({resolveDir:process.cwd(),contents:
  "import * as T from 'three';\n" + String.raw`
  window.textureRecovery=async ({kind,retire})=>{
    const picture=document.createElement('canvas'); picture.width=2; picture.height=2; const ctx=picture.getContext('2d');ctx.fillStyle='#ff0000';ctx.fillRect(0,0,2,2);
    const image=new Image(); image.src=picture.toDataURL('image/png'); await image.decode();
    const bitmap=kind==='bitmap'?await createImageBitmap(await (await fetch(image.src)).blob(),{premultiplyAlpha:'none',colorSpaceConversion:'none'}):null; const texture=kind==='png'?new T.Texture(image):kind==='bitmap'?new T.Texture(bitmap):new T.CanvasTexture(picture); texture.needsUpdate=true;
    const renderer=new T.WebGLRenderer({preserveDrawingBuffer:true});renderer.setSize(32,32); const gl=renderer.getContext(); const canvas=renderer.domElement;
    const scene=new T.Scene(),camera=new T.OrthographicCamera(-1,1,1,-1,0.1,10);camera.position.z=2;const geometry=new T.PlaneGeometry(1,1),material=new T.MeshBasicMaterial({map:texture});scene.add(new T.Mesh(geometry,material));
    const frame=()=>{renderer.render(scene,camera);const pixel=new Uint8Array(4);gl.readPixels(16,16,1,1,gl.RGBA,gl.UNSIGNED_BYTE,pixel);return [...pixel]};
    const before=frame(),initial=gl.getError();const ext=gl.getExtension('WEBGL_lose_context');const lost=new Promise(resolve=>canvas.addEventListener('webglcontextlost',event=>{event.preventDefault();if(retire)texture.dispose();resolve();},{once:true}));ext.loseContext();await lost;
    const restored=new Promise(resolve=>canvas.addEventListener('webglcontextrestored',resolve,{once:true}));await new Promise(resolve=>setTimeout(resolve,1000));ext.restoreContext();await Promise.race([restored,new Promise((_,reject)=>setTimeout(()=>reject(new Error('restore timeout')),8000))]);
    const after=frame(),drawError=gl.getError();material.dispose();const materialError=gl.getError();texture.dispose();const textureError=gl.getError();geometry.dispose();renderer.dispose(); bitmap?.close(); return {kind,retire,before,after,initial,drawError,materialError,textureError};
  };
  ` }));}}]});
assert.ok(bundle.success,bundle.logs.join("\n")); const code=await bundle.outputs[0]!.text();
const browser=await chromium.launch({headless:true,channel:existsSync(chromium.executablePath())?undefined:"chrome",args:["--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
try {const page=await browser.newPage();const errors:string[]=[];page.on("pageerror",e=>errors.push(e.message));page.on("console",m=>{if(m.type()==="error") errors.push(m.text())});await page.route("https://texture-recovery.test/**",r=>r.fulfill({contentType:r.request().url().endsWith("app.js")?"text/javascript":"text/html",body:r.request().url().endsWith("app.js")?code:'<script type="module" src="/app.js"></script>'}));await page.goto("https://texture-recovery.test/");await page.waitForFunction(()=>"textureRecovery" in window,undefined,{timeout:8000}); for(const kind of ["png","bitmap","canvas"]) for(const retire of [false,true]){const result=await page.evaluate(args=>(window as any).textureRecovery(args),{kind,retire});console.log(JSON.stringify(result));assert.deepEqual(result.before,result.after);assert.ok(result.before[0]>200);assert.equal(result.initial,0);assert.equal(result.drawError,0);assert.equal(result.materialError,0);if(retire)assert.equal(result.textureError,0);}assert.deepEqual(errors,[]);} finally {await browser.close();}
