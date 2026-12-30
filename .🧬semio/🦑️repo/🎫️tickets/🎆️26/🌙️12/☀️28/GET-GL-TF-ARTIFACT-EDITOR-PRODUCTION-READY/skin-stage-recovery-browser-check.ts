import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";

const world = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost");
const source = (path: string) => JSON.stringify(resolve(world, path));
const bundle = await Bun.build({
  entrypoints: ["morph-strokes-entry"],
  target: "browser",
  plugins: [{
    name: "morph-strokes-browser",
    setup(builder) {
      builder.onResolve({ filter: /^@semio-tech\/framework\/infinite\/world\/r3f$/ }, () => ({
        path: resolve("🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🧷️r3f-foundation/🟦️.ts"),
      }));
      builder.onResolve({ filter: /^@semio-tech\/ui-react$/ }, ({ path }) => ({ path, namespace: "stroke-three-port" }));
      builder.onLoad({ filter: /.*/, namespace: "stroke-three-port" }, () => ({
        resolveDir: process.cwd(),
        contents: "import * as three from 'three'; export * from 'three'; export { Sphere as ThreeSphere } from 'three'; export { MeshBVH } from 'three-mesh-bvh'; export const sceneHostPort = { three, fiber: {}, drei: {} };",
      }));
      builder.onResolve({ filter: /^morph-strokes-entry$/ }, ({ path }) => ({ path, namespace: "morph-strokes" }));
      builder.onLoad({ filter: /.*/, namespace: "morph-strokes" }, () => ({
        resolveDir: process.cwd(),
        contents: `
          import * as T from "three";
          import { createRigTransportStore } from ${source("🎞️rig/⏯️transport/🟦️.ts")};
          import { createRigStage } from ${source("🎞️rig/🎭️stage/🟦️.ts")};
          import { bindWorldSkinInfluences } from ${source("🎞️rig/🦴️pose/🦵️influences/🟦️.ts")};
          const renderer=new T.WebGLRenderer({preserveDrawingBuffer:true}); renderer.setSize(256,128); const gl=renderer.getContext();
          const camera=new T.OrthographicCamera(-2,2,1,-1,0.1,10); camera.position.z=3;
          const scene=new T.Scene(), group=new T.Group(), root=new T.Group(); root.userData.world3dInstanceId='node-2-0'; group.add(root); scene.add(group);
          const geometry=new T.BufferGeometry(); geometry.setAttribute('position',new T.Float32BufferAttribute([-0.15,-0.15,0,0.15,-0.15,0,0,0.15,0],3));
          const joints=new Uint16Array(36), weights=new Float32Array(36); for(let v=0;v<3;v++){weights[v*12]=0.1;joints[v*12+4]=1;weights[v*12+4]=0.3;joints[v*12+8]=1;weights[v*12+8]=0.6;} bindWorldSkinInfluences(geometry,3,null,joints,weights);
          const material=new T.MeshBasicMaterial({color:0xffffff,side:T.DoubleSide}); const mesh=new T.Mesh(geometry,material); mesh.frustumCulled=false; root.add(mesh);
          const identity=new T.Matrix4().elements; const nodes=[0,0.5,0].map((x,i)=>({id:'node-'+i,parent:-1,translation:[x,0,0],rotation:[0,0,0,1],scale:[1,1,1],weights:[]}));
          const lane={nodes,order:[0,1,2],frame:identity,skins:[{joints:[0,1],inverseBind:new Float32Array([...identity,...identity])}],bindings:[{instance:'node-2-0',node:2,skin:0}],clips:[{id:'motion',name:'motion',duration:1,disabled:null,channels:[{node:1,path:'translation',interpolation:'LINEAR',width:3,times:new Float32Array([0,1]),values:new Float32Array([0.5,0,0,1.5,0,0])}]}],lights:[],cameras:[],variants:new Map(),animatedNodes:new Set(),skinnedInstances:new Set(['node-2-0'])};
          const transport=createRigTransportStore(); transport.send({type:'clips',clips:lane.clips}); transport.send({type:'seek',time:0.5}); const kit={Bone:T.Bone,Skeleton:T.Skeleton,SkinnedMesh:T.SkinnedMesh,DirectionalLight:T.DirectionalLight,PointLight:T.PointLight,SpotLight:T.SpotLight,Matrix4:T.Matrix4,BufferGeometry:T.BufferGeometry}; const view={scene,camera,controls:null,size:{width:256,height:128},invalidate:()=>{},gl:{capabilities:{maxTextureSize:4},domElement:renderer.domElement,getContext:()=>gl,shadowMap:renderer.shadowMap}};
          const stage=createRigStage(kit,lane,transport.get,()=>view,group);
          function frame(){renderer.render(scene,camera); const pixels=new Uint8Array(256*128*4);gl.readPixels(0,0,256,128,gl.RGBA,gl.UNSIGNED_BYTE,pixels); return Array.from(pixels);}
          function verifyEdit(beforeBounds) {
            const retained = { geometry: mesh.geometry, material: mesh.material, skeleton: mesh.skeleton };
            const boneTexture = mesh.skeleton.boneTexture;
            const upload = gl.texSubImage2D;
            let deviceUploads = 0;
            gl.texSubImage2D = function (...args) {
              if (args.includes(boneTexture.image.data)) deviceUploads += 1;
              return upload.apply(this,args);
            };
            const initialVersion = boneTexture.version;
            for (const x of [0.1,-0.1,0]) {
              camera.position.x = x;
              renderer.render(scene,camera);
            }
            const cameraUploads = boneTexture.version-initialVersion;
            const deviceAfterCamera = deviceUploads;
            const beforeMove = boneTexture.version;
            for (const x of [0.25,0]) {
              mesh.position.x = x;
              renderer.render(scene,camera);
            }
            const transformUploads = boneTexture.version-beforeMove;
            const deviceAfterTransform = deviceUploads;
            const beforeEdit = boneTexture.version;
            const oldChannel = lane.clips[0].channels[0];
            const channel = { ...oldChannel, values: new Float32Array([1,0,0,2,0,0]) };
            const edited = { ...lane, clips: [{ ...lane.clips[0], channels: [channel] }] };
            const updated = stage.update(edited);
            const next = frame();
            const xs = [];
            for (let at=0; at<next.length; at+=4) if (next[at]>128) xs.push((at/4)%256);
            const bounds = [Math.min(...xs), Math.max(...xs)];
            const shift = bounds.map((value, at) => value-beforeBounds[at]);
            const reused = mesh.geometry===retained.geometry && mesh.material===retained.material && mesh.skeleton===retained.skeleton && mesh.skeleton.boneTexture===boneTexture;
            const editUploads = boneTexture.version-beforeEdit;
            const deviceAfterEdit = deviceUploads;
            renderer.render(scene,camera);
            const repeatedEditUploads = boneTexture.version-beforeEdit-editUploads;
            const incompatibleRejected = !stage.update({ ...edited, skins: [{ ...lane.skins[0], joints: [1,0] }] });
            gl.texSubImage2D = upload;
            return { updated, reused, shift, incompatibleRejected, cameraUploads, transformUploads, editUploads, repeatedEditUploads,
              deviceUploads: [deviceAfterCamera, deviceAfterTransform-deviceAfterCamera, deviceAfterEdit-deviceAfterTransform, deviceUploads-deviceAfterEdit] };
          }
          window.stageRecovery=async()=>{const before=frame();const prepared=mesh.geometry!==geometry, layered=mesh.material.customProgramCacheKey().includes('world-skin-array'); const ext=gl.getExtension('WEBGL_lose_context'),canvas=renderer.domElement; const lost=new Promise(resolve=>canvas.addEventListener('webglcontextlost',event=>{event.preventDefault();resolve();},{once:true})); ext.loseContext(); await lost; const retired=mesh.geometry===geometry && mesh.material===material; const restored=new Promise(resolve=>canvas.addEventListener('webglcontextrestored',resolve,{once:true})); await new Promise(resolve=>setTimeout(resolve,1000)); ext.restoreContext();await Promise.race([restored,new Promise((_,reject)=>setTimeout(()=>reject(new Error('stage restore timeout')),8000))]); const after=frame();let different=0,lit=0;for(let i=0;i<before.length;i++){if(before[i]!==after[i]) different++; if(i%4===0 && before[i]>128)lit++;} const rebuilt=mesh.geometry!==geometry; const paused=transport.get().posed && !transport.get().playing && transport.get().time===0.5; const xs=[];for(let i=0;i<before.length;i+=4) if(before[i]>128)xs.push((i/4)%256);const bounds=[Math.min(...xs),Math.max(...xs)];const edit=verifyEdit(bounds);const drawError=gl.getError();stage.release();const released=mesh.geometry===geometry && mesh.material===material;return {prepared,layered,retired,rebuilt,released,paused,bounds,different,lit,edit,drawError,releaseError:gl.getError()};};
`,
      }));
    },
  }],
});
assert.ok(bundle.success, bundle.logs.join("\n"));
const code = await bundle.outputs[0]!.text();
const browser = await chromium.launch({ headless:true, channel:existsSync(chromium.executablePath())?undefined:"chrome", args:["--use-angle=swiftshader","--enable-unsafe-swiftshader"] });
try {
 const page=await browser.newPage(); const errors:string[]=[]; page.on("pageerror",e=>errors.push(e.message)); page.on("console",m=>{if(m.type()==="error") errors.push(m.text())});
 await page.route("https://rig-stage.test/**",r=>r.fulfill({contentType:r.request().url().endsWith("app.js")?"text/javascript":"text/html",body:r.request().url().endsWith("app.js")?code:'<script type="module" src="/app.js"></script>'})); await page.goto("https://rig-stage.test/"); await page.waitForFunction(()=>"stageRecovery" in window,undefined,{timeout:8000});
 const value=await page.evaluate(()=>(window as any).stageRecovery()); console.log(JSON.stringify(value)); assert.deepEqual(errors,[]); assert.equal(value.prepared,true); assert.equal(value.layered,true); assert.equal(value.retired,true); assert.equal(value.rebuilt,true); assert.equal(value.paused,true); assert.ok(value.bounds[0]>=174 && value.bounds[1]<=196); assert.equal(value.released,true); assert.ok(value.lit>50); assert.equal(value.different,0); assert.equal(value.drawError,0); assert.equal(value.releaseError,0);
  assert.equal(value.edit.updated,true);
  assert.equal(value.edit.reused,true);
  assert.equal(value.edit.incompatibleRejected,true);
  assert.equal(value.edit.cameraUploads,0);
  assert.equal(value.edit.transformUploads,0);
  assert.equal(value.edit.editUploads,1);
  assert.equal(value.edit.repeatedEditUploads,0);
  assert.deepEqual(value.edit.deviceUploads,[0,0,1,0]);
  assert.ok(value.edit.shift.every((pixels: number) => pixels >= 28 && pixels <= 30), JSON.stringify(value.edit));
} finally { await browser.close(); }
