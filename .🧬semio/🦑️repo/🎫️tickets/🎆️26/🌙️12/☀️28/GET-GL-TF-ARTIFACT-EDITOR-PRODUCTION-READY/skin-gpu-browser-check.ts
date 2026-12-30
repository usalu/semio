import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";

const helper = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🦵️gpu-skin/🟦️.ts");
const owner = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🎭️stage/🦵️draw/🟦️.ts");
const result = await Bun.build({ entrypoints: ["skin-gpu-entry"], target: "browser", plugins: [{ name: "skin-gpu", setup(builder) {
  builder.onResolve({ filter: /^@semio-tech\/ui-react$/ }, ({ path }) => ({ path, namespace: "three-port" }));
  builder.onLoad({ filter: /.*/, namespace: "three-port" }, () => ({ resolveDir: process.cwd(), contents: "export * from 'three';" }));
  builder.onResolve({ filter: /^skin-gpu-entry$/ }, ({ path }) => ({ path, namespace: "entry" }));
  builder.onLoad({ filter: /.*/, namespace: "entry" }, () => ({ resolveDir: process.cwd(), contents: 
    "import * as T from 'three';\nimport {createWorldSkinTexture,createWorldSkinMaterial} from " + JSON.stringify(helper) + ";\nimport {attachWorldSkinDraw} from " + JSON.stringify(owner) + ";\n" +
    String.raw`
    const renderer = new T.WebGLRenderer({preserveDrawingBuffer:true});
    renderer.setSize(256, 128);
    renderer.setClearColor(0x000000);
    const camera = new T.OrthographicCamera(-2,2,1,-1,0.1,10); camera.position.z=3;
    const scene = new T.Scene();
    const source = new T.MeshBasicMaterial({color:0xffffff, side:T.DoubleSide});
    const bones = Array.from({length: 6}, (_, i) => {const bone=new T.Bone(); bone.position.x=i*0.1; bone.updateMatrixWorld(true); return bone;});
    const skeleton = new T.Skeleton(bones, bones.map(() => new T.Matrix4()));
    const geometry = () => {const g=new T.BufferGeometry(); g.setAttribute('position',new T.Float32BufferAttribute([-0.15,-0.15,0, 0.15,-0.15,0, 0,0.15,0],3)); g.setAttribute('skinIndex',new T.Uint16BufferAttribute(new Uint16Array(12),4)); g.setAttribute('skinWeight',new T.Float32BufferAttribute(new Float32Array(12),4)); return g;};
    const resources=[];
    function mesh(y, joint, tint) {
      const joints=new Uint16Array(36), weights=new Float32Array(36);
      for(let v=0;v<3;v++) { joints[v*12+0]=0; weights[v*12+0]=0.1; joints[v*12+4]=joint; weights[v*12+4]=0.3; joints[v*12+8]=5; weights[v*12+8]=0.6; }
      const skin=createWorldSkinTexture({stride:12,joints,weights},renderer.capabilities.maxTextureSize);
      const wrapped=createWorldSkinMaterial(source,skin);
      const m=new T.SkinnedMesh(geometry(),wrapped.material); m.bind(skeleton,new T.Matrix4()); m.bindMode='detached'; m.position.y=y; m.frustumCulled=false; m.userData.tint=tint;
      scene.add(m); resources.push([skin,wrapped,m,{stride:12,joints,weights}]); return m;
    }
    mesh(-0.45,1,0); mesh(0.45,4,1);
    const pointGeometry=new T.BufferGeometry(); pointGeometry.setAttribute('position',new T.Float32BufferAttribute([0,0,0],3));
    const pointSkin=createWorldSkinTexture({stride:4,joints:new Uint16Array([5,0,0,0]),weights:new Float32Array([1,0,0,0])},renderer.capabilities.maxTextureSize);
    const pointMaterial=createWorldSkinMaterial(new T.PointsMaterial({color:0xffffff,size:8,sizeAttenuation:false}),pointSkin);
    const point=new T.Points(pointGeometry,pointMaterial.material); point.isSkinnedMesh=true; point.skeleton=skeleton; point.bindMatrix=new T.Matrix4(); point.bindMatrixInverse=new T.Matrix4(); point.frustumCulled=false; point.visible=false; scene.add(point);
    window.checkLayered=async()=>{
      const gl=renderer.getContext(); const frame=()=>{scene.updateMatrixWorld(true); renderer.render(scene,camera); const pixels=new Uint8Array(256*128*4); gl.readPixels(0,0,256,128,gl.RGBA,gl.UNSIGNED_BYTE,pixels); return pixels;};
      const before=frame(); let replacements=resources.map(([skin,wrapped,mesh,influences])=>{const array=createWorldSkinTexture(influences,4,2); const material=createWorldSkinMaterial(source,array); mesh.material=material.material; return {array,material,mesh,wrapped,influences};}); const after=frame(); let differences=0; for(let i=0;i<before.length;i++) if(before[i]!==after[i]) differences++; const layered=replacements.map(r=>r.array.layered); const dimensions=replacements.map(r=>[r.array.texture.image.width,r.array.texture.image.height,r.array.texture.image.depth]);
      const ext=gl.getExtension('WEBGL_lose_context'), canvas=renderer.domElement; const lost=new Promise(resolve=>canvas.addEventListener('webglcontextlost',event=>{event.preventDefault(); for(const r of replacements){r.material.dispose(); r.array.dispose();} resolve();},{once:true})); ext.loseContext(); await lost; const restored=new Promise(resolve=>canvas.addEventListener('webglcontextrestored',resolve,{once:true})); await new Promise(resolve=>setTimeout(resolve,1000)); ext.restoreContext(); await Promise.race([restored,new Promise((_,reject)=>setTimeout(()=>reject(new Error('layered context restore timeout')),8000))]);
      replacements=replacements.map(r=>{const array=createWorldSkinTexture(r.influences,4,2); const material=createWorldSkinMaterial(source,array); r.mesh.material=material.material; return {...r,array,material};}); const recovered=frame(); let recoveryDifferences=0; for(let i=0;i<after.length;i++) if(after[i]!==recovered[i]) recoveryDifferences++; const drawError=gl.getError(); for(const r of replacements){r.mesh.material=r.wrapped.material;r.material.dispose();r.array.dispose();} return {differences,recoveryDifferences,layered,dimensions,drawError,error:gl.getError()};
    };
    window.checkRecovery=async()=>{
      const canvas=renderer.domElement, gl=renderer.getContext(), ext=gl.getExtension('WEBGL_lose_context'); if(!ext) throw new Error('WEBGL_lose_context unavailable');
      const frame=()=>{scene.updateMatrixWorld(true); renderer.render(scene,camera); const pixels=new Uint8Array(256*128*4); gl.readPixels(0,0,256,128,gl.RGBA,gl.UNSIGNED_BYTE,pixels); const bounds=[[],[]]; for(let y=0;y<128;y++) for(let x=0;x<256;x++) if(pixels[(y*256+x)*4]>128) bounds[y<64?0:1].push(x); return bounds.map(xs=>[xs.length,Math.min(...xs),Math.max(...xs)]);};
      const before=frame(); const lost=new Promise(resolve=>canvas.addEventListener('webglcontextlost',event=>{event.preventDefault(); resolve();},{once:true})); ext.loseContext(); await lost; const restored=new Promise(resolve=>canvas.addEventListener('webglcontextrestored',resolve,{once:true})); await new Promise(resolve=>setTimeout(resolve,1000)); ext.restoreContext(); await Promise.race([restored,new Promise((_,reject)=>setTimeout(()=>reject(new Error("context restore timeout")),8000))]); return {before,after:frame(),error:gl.getError()};
    };
    window.checkSkin=()=>{
      scene.updateMatrixWorld(true); renderer.render(scene,camera);
      const gl=renderer.getContext(), pixels=new Uint8Array(256*128*4); gl.readPixels(0,0,256,128,gl.RGBA,gl.UNSIGNED_BYTE,pixels);
      const bounds=[[],[]]; for(let y=0;y<128;y++) for(let x=0;x<256;x++) if(pixels[(y*256+x)*4]>128) bounds[y<64?0:1].push(x);
      const programs=renderer.info.programs.length; for(const item of resources) item[2].visible=false; point.visible=true; renderer.render(scene,camera); gl.readPixels(0,0,256,128,gl.RGBA,gl.UNSIGNED_BYTE,pixels); const xs=[]; for(let y=0;y<128;y++) for(let x=0;x<256;x++) if(pixels[(y*256+x)*4]>128) xs.push(x);
      const lineScene=new T.Scene(); const lineGeometry=new T.BufferGeometry(); lineGeometry.setAttribute('position',new T.Float32BufferAttribute([-0.15,0,0,0.15,0,0],3)); lineGeometry.setAttribute('skinIndex',new T.Uint16BufferAttribute(new Uint16Array(8),4)); lineGeometry.setAttribute('skinWeight',new T.Float32BufferAttribute(new Float32Array(8),4)); const lineJoints=new Uint16Array(24), lineWeights=new Float32Array(24); for(let v=0;v<2;v++){lineJoints[v*12+4]=1;lineWeights[v*12+4]=0.3;lineJoints[v*12+8]=5;lineWeights[v*12+8]=0.7;} const lineSkin=createWorldSkinTexture({stride:12,joints:lineJoints,weights:lineWeights},renderer.capabilities.maxTextureSize); const line=new T.LineSegments(lineGeometry,new T.LineBasicMaterial({color:0xffffff})); line.isSkinnedMesh=true; line.skeleton=skeleton; line.bindMatrix=new T.Matrix4(); line.bindMatrixInverse=new T.Matrix4(); line.frustumCulled=false; const lineDraw=attachWorldSkinDraw(line,lineSkin); lineDraw.sync(false); lineScene.add(line); renderer.render(lineScene,camera); gl.readPixels(0,0,256,128,gl.RGBA,gl.UNSIGNED_BYTE,pixels); const lineXs=[]; for(let y=0;y<128;y++) for(let x=0;x<256;x++) if(pixels[(y*256+x)*4]>128) lineXs.push(x); lineDraw.dispose();
      const shadowScene=new T.Scene(); const light=new T.DirectionalLight(0xffffff,2); light.position.set(0,0,3); light.castShadow=true; light.shadow.mapSize.set(512,512); light.shadow.camera.left=-2; light.shadow.camera.right=2; light.shadow.camera.top=1; light.shadow.camera.bottom=-1; light.shadow.camera.near=0.1; light.shadow.camera.far=10; light.shadow.bias=-0.0001; shadowScene.add(light,light.target);
      const receiver=new T.Mesh(new T.PlaneGeometry(4,2),new T.MeshStandardMaterial({color:0xffffff,roughness:1})); receiver.position.z=-0.5; receiver.receiveShadow=true; shadowScene.add(receiver);
      const caster=resources[0][2]; caster.position.y=0; caster.visible=true; caster.castShadow=true; caster.material=source; source.colorWrite=false; const shadowSkin=createWorldSkinTexture(resources[0][3],4,2); const draw=attachWorldSkinDraw(caster,shadowSkin); draw.sync(true); shadowScene.add(caster); renderer.shadowMap.enabled=true; renderer.render(shadowScene,camera); gl.readPixels(0,0,256,128,gl.RGBA,gl.UNSIGNED_BYTE,pixels); const shadow=[]; for(let y=54;y<74;y++) for(let x=100;x<170;x++) if(pixels[(y*256+x)*4]<180) shadow.push(x);
      light.visible=false; const pointLight=new T.PointLight(0xffffff,2,0,0); pointLight.position.set(0,0,3); pointLight.castShadow=true; pointLight.shadow.mapSize.set(512,512); pointLight.shadow.camera.near=0.1; pointLight.shadow.camera.far=10; pointLight.shadow.bias=-0.0001; shadowScene.add(pointLight); renderer.render(shadowScene,camera); gl.readPixels(0,0,256,128,gl.RGBA,gl.UNSIGNED_BYTE,pixels); const pointShadow=[]; for(let y=54;y<74;y++) for(let x=100;x<175;x++) if(pixels[(y*256+x)*4]<180) pointShadow.push(x);
      const hadDepth=!!caster.customDepthMaterial, hadDistance=!!caster.customDistanceMaterial; draw.dispose(); shadowSkin.dispose(); const shadowDisposalError=gl.getError(); const restored=caster.material===source && caster.customDepthMaterial===undefined && caster.customDistanceMaterial===undefined;
      return { hadDepth, hadDistance, restored, shadowDisposalError, pointShadow:[pointShadow.length,Math.min(...pointShadow),Math.max(...pointShadow)], line:[lineXs.length,Math.min(...lineXs),Math.max(...lineXs)], bounds:bounds.map(xs=>[xs.length,Math.min(...xs),Math.max(...xs)]), point:[xs.length,Math.min(...xs),Math.max(...xs)], shadow:[shadow.length,Math.min(...shadow),Math.max(...shadow)], error:gl.getError(), programs, maxAttribs:gl.getParameter(gl.MAX_VERTEX_ATTRIBS) };
    };
    ` }));
} }] });
assert.ok(result.success, result.logs.join("\n"));
const code = await result.outputs[0]!.text();
const browser=await chromium.launch({headless:true,channel:existsSync(chromium.executablePath())?undefined:"chrome",args:["--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
try {
 const page=await browser.newPage(); const errors:string[]=[]; page.on("pageerror",e=>errors.push(e.message)); page.on("console",m=>{if(m.type()==="error") errors.push(m.text())});
 await page.route("https://skin-gpu.test/**",r=>r.fulfill({contentType:r.request().url().endsWith("app.js")?"text/javascript":"text/html",body:r.request().url().endsWith("app.js")?code:'<script type="module" src="/app.js"></script>'}));
 await page.goto("https://skin-gpu.test/"); await page.waitForFunction(()=>"checkSkin" in window,undefined,{timeout:8000});
 const recovery=await page.evaluate(()=>(window as any).checkRecovery()); assert.deepEqual(recovery.before,recovery.after); assert.equal(recovery.error,0); console.log(JSON.stringify({recovery}));
 const layered=await page.evaluate(()=>(window as any).checkLayered()); assert.deepEqual(layered.layered,[true,true]); assert.deepEqual(layered.dimensions,[[4,3,2],[4,3,2]]); assert.equal(layered.differences,0); assert.equal(layered.recoveryDifferences,0); assert.equal(layered.drawError,0); assert.equal(layered.error,0); console.log(JSON.stringify({layered}));
 const value=await page.evaluate(()=>(window as any).checkSkin());
 console.log(JSON.stringify(value)); assert.deepEqual(errors,[]); assert.equal(value.error,0); assert.equal(value.programs,1); assert.equal(value.hadDepth,true); assert.equal(value.hadDistance,true); assert.equal(value.restored,true); assert.ok(value.line[0]>10); assert.ok(Math.abs(value.line[1]-143)<2); assert.ok(Math.abs(value.line[2]-161)<2); assert.ok(value.pointShadow[0] > 30); assert.ok(value.pointShadow[1] > 133 && value.pointShadow[2] < 170); assert.ok(value.shadow[0] > 30); assert.ok(value.shadow[1] > 133 && value.shadow[2] < 162); assert.ok(value.point[0] >= 50); assert.ok(Math.abs((value.point[1]+value.point[2])/2 - 160) < 1);
 for(let i=0;i<2;i++){ const shift=0.1*0+0.3*(i?0.4:0.1)+0.6*0.5; const expectedMin=(shift-0.15+2)*64; const expectedMax=(shift+0.15+2)*64; assert.ok(value.bounds[i][0]>50); assert.ok(Math.abs(value.bounds[i][1]-expectedMin)<2); assert.ok(Math.abs(value.bounds[i][2]-expectedMax)<2); }
 console.log(JSON.stringify(value));
} finally { await browser.close(); }
