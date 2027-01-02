import { expect, test } from "bun:test";
import progressFixture from "./world-pick-progress.json";
import coordinateFixture from "./world-pick-coordinates.json";
import { Box3, Camera, Matrix4, Mesh, PerspectiveCamera, Raycaster, Vector2, Vector3 } from "three";
import { worldCanvasActorEventsV1 } from "../../../../../../../🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/🛑️events/🟦️.ts";
import { createWorldPickGateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🛑️pick-gate/🟦️.ts";

test("registered surface starts only on its cached ray and retains cancelled-press fence", () => {
  const gate = createWorldPickGateV1(); const camera = new PerspectiveCamera(60,1,.1,100); camera.updateProjectionMatrix(); camera.updateMatrixWorld();
  gate.bindView(camera, () => ({left:0,top:0,width:100,height:100}));
  let state: "idle" | "pending" | "ready" | "failed" = "idle", started = 0;
  const remove = gate.register({snapshot: () => ({state, generation:1, current:true, bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)), matrixWorld:new Matrix4(), fallback:false}), start: () => { state = "pending"; started++; }});
  const event = (x:number) => ({clientX:x,clientY:50,pointerId:7}) as PointerEvent;
  expect(gate.allow("onPointerMove",event(0))).toBe(true); expect(started).toBe(0);
  expect(gate.allow("onPointerDown",event(50))).toBe(false); expect(started).toBe(1);
  state="ready"; expect(gate.allow("onPointerUp",event(50))).toBe(false); expect(gate.allow("onClick",event(50))).toBe(false);
  expect(gate.allow("onPointerDown",event(50))).toBe(true); remove(); expect(gate.allow("onPointerMove",event(50))).toBe(true);
});

test("readiness recasts only a live pointer for the same surface and camera generation", async () => {
  const gate = createWorldPickGateV1(); const camera = new PerspectiveCamera(60,1,.1,100); camera.updateProjectionMatrix(); camera.updateMatrixWorld();
  gate.bindView(camera, () => ({left:0,top:0,width:100,height:100}));
  let state: "pending" | "ready" = "pending", generation = 1, notify = () => {}, recasts = 0;
  gate.register({snapshot: () => ({state,generation,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){},subscribe(listener) { notify = listener; return () => {}; }});
  gate.bindRecast(() => { recasts++; });
  const e = () => { const event = {clientX:50,clientY:50,pointerId:7,buttons:0} as PointerEvent; gate.bindR3fPoint(event,50,50,100,100,camera,()=>({camera,width:100,height:100})); return event; };
  expect(gate.allow("onPointerMove", e())).toBe(false); state="ready"; notify(); await new Promise(resolve => setTimeout(resolve,0)); expect(recasts).toBe(1);
  state="pending"; gate.allow("onPointerMove",e()); camera.position.x=1; state="ready"; notify(); await new Promise(resolve => setTimeout(resolve,0)); expect(recasts).toBe(1);
  state="pending"; gate.allow("onPointerMove",e()); generation++; state="ready"; notify(); await new Promise(resolve => setTimeout(resolve,0)); expect(recasts).toBe(1);
});

test("cancelled pointer capture prevents fresh delivery until retirement is acknowledged", () => {
  const gate = createWorldPickGateV1(); const camera = new PerspectiveCamera(60,1,.1,100); camera.updateProjectionMatrix(); camera.updateMatrixWorld();
  gate.bindView(camera, () => ({left:0,top:0,width:100,height:100}));
  let state: "pending" | "ready" = "pending", cancelled = 0;
  gate.register({snapshot: () => ({state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){}});
  gate.setCancelCapture(() => { cancelled++; return true; });
  const e = () => ({clientX:50,clientY:50,pointerId:7,buttons:1}) as PointerEvent;
  expect(gate.allow("onPointerMove", e())).toBe(false); expect(cancelled).toBe(1);
  state="ready"; expect(gate.allow("onPointerDown", e())).toBe(false);
  gate.retireCapture(7); expect(gate.allow("onPointerDown", e())).toBe(true);
});

test("manager reconnect preserves the readiness recast binding", () => {
  let bound = 0, unbound = 0;
  const gate = { allow: () => true, bindRecast: () => { bound++; }, unbindRecast: () => { unbound++; } };
  const state: any = { internal: {}, set: (f: any) => Object.assign(state, f(state)) };
  const store: any = { getState: () => state };
  const manager = worldCanvasActorEventsV1(gate)(store) as ReturnType<typeof events>;
  state.events = manager;
  manager.connect!(new EventTarget() as never);
  expect(bound - unbound).toBe(1);
  manager.disconnect!();
  expect(bound - unbound).toBe(0);
});

test("capture cancelled during a previously delivered press cannot later click through", () => {
  const gate = createWorldPickGateV1(); const camera = new PerspectiveCamera(60,1,.1,100); camera.updateProjectionMatrix(); camera.updateMatrixWorld();
  gate.bindView(camera, () => ({left:0,top:0,width:100,height:100}));
  let state: "pending" | "ready" = "ready";
  gate.register({snapshot: () => ({state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){}});
  gate.setCancelCapture(() => true);
  const e = () => ({clientX:50,clientY:50,pointerId:7,buttons:1}) as PointerEvent;
  expect(gate.allow("onPointerDown",e())).toBe(true);
  state="pending"; expect(gate.allow("onPointerMove",e())).toBe(false);
  state="ready"; gate.retireCapture(7);
  expect(gate.allow("onPointerUp",e())).toBe(false);
  expect(gate.allow("onClick",e())).toBe(false);
});

test("an explicit exact synchronous fallback is allowed even with stale acceleration bounds", () => {
  const gate = createWorldPickGateV1();
  gate.register({snapshot: () => ({state:"failed",generation:1,current:false,bounds:null,matrixWorld:new Matrix4(),fallback:true}),start(){}});
  expect(gate.allow("onPointerDown", {clientX:0,clientY:0,pointerId:7} as PointerEvent)).toBe(true);
});

test("only ray-started preparations publish aggregate progress and cancellation", async () => {
  const gate = createWorldPickGateV1(); const camera = new PerspectiveCamera(60,1,.1,100); camera.updateProjectionMatrix(); camera.updateMatrixWorld();
  gate.bindView(camera, () => ({left:0,top:0,width:100,height:100}));
  let changes=0,cancels=0,recasts=0; gate.bindRecast(()=>recasts++); const off=gate.subscribeStatus(()=>changes++);
  for (const progress of progressFixture.progress) {
    let state: "idle" | "pending" | "failed" = "idle", notify=()=>{};
    gate.register({snapshot:()=>({state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:state==="failed",progress}),start(){state="pending";notify();},cancel(){cancels++;state="failed";notify();},subscribe(listener){notify=listener;return ()=>{};}});
  }
  expect(gate.progress()).toBeNull();
  expect(gate.allow("onPointerMove",{clientX:50,clientY:50,pointerId:7,buttons:0} as PointerEvent)).toBe(false);
  expect(gate.progress()).toBe(progressFixture.expected);
  gate.cancel(); expect(cancels).toBe(2); expect(gate.progress()).toBeNull(); expect(changes).toBeGreaterThan(0); await new Promise(resolve=>setTimeout(resolve,0)); expect(recasts).toBe(0); off();
});

test("a synchronous refusal uses exact fallback on the same event", () => {
  const gate=createWorldPickGateV1();const camera=new PerspectiveCamera(60,1,.1,100);camera.updateProjectionMatrix();camera.updateMatrixWorld();gate.bindView(camera,()=>({left:0,top:0,width:100,height:100}));
  let state:"idle"|"failed"="idle";
  gate.register({snapshot:()=>({state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:state==="failed"}),start(){state="failed";}});
  expect(gate.allow("onPointerDown",{clientX:50,clientY:50,pointerId:7} as PointerEvent)).toBe(true);
});

test("status snapshot getters are pure even if lease snapshots notify synchronously", () => {
  const gate=createWorldPickGateV1();const camera=new PerspectiveCamera(60,1,.1,100);camera.updateProjectionMatrix();camera.updateMatrixWorld();gate.bindView(camera,()=>({left:0,top:0,width:100,height:100}));
  let state:"idle"|"pending"="idle", reads=0, notify=()=>{}, once=false;
  gate.register({snapshot(){reads++;if(state==="pending"&&!once){once=true;notify();}return {state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false,progress:.25};},start(){state="pending";notify();},cancel(){},subscribe(listener){notify=listener;return ()=>{};}});
  gate.allow("onPointerMove",{clientX:50,clientY:50,pointerId:7,buttons:0} as PointerEvent);
  const captured=reads; expect(gate.progress()).toBe(.25);expect(gate.canCancel()).toBe(true);expect(reads).toBe(captured);
});

test("a click with an unavailable pointer id cannot revive a blocked press", () => {
  const gate=createWorldPickGateV1();const camera=new PerspectiveCamera(60,1,.1,100);camera.updateProjectionMatrix();camera.updateMatrixWorld();gate.bindView(camera,()=>({left:0,top:0,width:100,height:100}));
  let state:"pending"|"ready"="pending";
  gate.register({snapshot:()=>({state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){}});
  expect(gate.allow("onPointerDown",{clientX:50,clientY:50,pointerId:7} as PointerEvent)).toBe(false);
  state="ready";expect(gate.allow("onClick",{clientX:50,clientY:50,pointerId:-1} as PointerEvent)).toBe(false);
});

test("R3F offset coordinates cannot bypass a pending client-rect preflight", () => {
  const gate=createWorldPickGateV1();const camera=new PerspectiveCamera(60,1,.1,100);camera.updateProjectionMatrix();camera.updateMatrixWorld();gate.bindView(camera,()=>({left:0,top:0,width:100,height:100}));
  gate.register({snapshot:()=>({state:"pending",generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){}});
  const state:any={camera,raycaster:new Raycaster(),pointer:new Vector2(),size:{width:coordinateFixture.size[0],height:coordinateFixture.size[1]},internal:{interaction:[],hovered:new Map(),capturedMap:new Map(),initialClick:[0,0],initialHits:[],lastEvent:{current:null}}};
  state.set=(f:any)=>Object.assign(state,typeof f==="function"?f(state):f); const store:any={getState:()=>state,setState:state.set};
  const manager=worldCanvasActorEventsV1(gate)(store) as ReturnType<typeof events>;state.events=manager;
  const rear=new Mesh();let down=0;rear.raycast=(r,h)=>h.push({distance:5,point:r.ray.at(5,new Vector3()),object:rear});
  (rear as any).__r3f={root:store,eventCount:1,handlers:{onPointerDown:()=>down++}};state.internal.interaction=[rear];
  const event={clientX:coordinateFixture.client[0],clientY:coordinateFixture.client[1],offsetX:coordinateFixture.offset[0],offsetY:coordinateFixture.offset[1],pointerId:7,target:{}} as PointerEvent;
  manager.handlers!.onPointerDown(event);
  expect(down).toBe(coordinateFixture.expectedRearDown);
});

test("an unsupported camera fails closed instead of casting a default ray", () => {
  const gate=createWorldPickGateV1();gate.bindView(new Camera(),()=>({left:0,top:0,width:100,height:100}));
  gate.register({snapshot:()=>({state:"pending",generation:1,current:true,bounds:new Box3(new Vector3(9,-1,-3),new Vector3(11,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){}});
  expect(gate.allow("onPointerMove",{clientX:0,clientY:50,pointerId:7,buttons:0} as PointerEvent)).toBe(false);
});

test("R3F camera replacement retires a pending hover without another pointer event", async () => {
  const gate=createWorldPickGateV1(),camera=new PerspectiveCamera(60,1,.1,100);camera.updateProjectionMatrix();camera.updateMatrixWorld();gate.bindView(camera,()=>({left:0,top:0,width:100,height:100}));
  let stateName:"pending"|"ready"="pending",notify=()=>{},moves=0;
  gate.register({snapshot:()=>({state:stateName,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){},subscribe(listener){notify=listener;return()=>{};}});
  const state:any={camera,raycaster:new Raycaster(),pointer:new Vector2(),size:{width:100,height:100},internal:{interaction:[],hovered:new Map(),capturedMap:new Map(),initialClick:[0,0],initialHits:[],lastEvent:{current:null}}};state.set=(f:any)=>Object.assign(state,typeof f==="function"?f(state):f);
  const store:any={getState:()=>state,setState:state.set},manager=worldCanvasActorEventsV1(gate)(store) as ReturnType<typeof events>;state.events=manager;
  const rear=new Mesh();rear.raycast=(r,h)=>h.push({distance:5,point:r.ray.at(5,new Vector3()),object:rear});(rear as any).__r3f={root:store,eventCount:1,handlers:{onPointerMove:()=>moves++}};state.internal.interaction=[rear];
  manager.handlers!.onPointerMove({clientX:50,clientY:50,offsetX:50,offsetY:50,pointerId:7,buttons:0,target:{}} as PointerEvent);
  const replacement=new PerspectiveCamera(60,1,.1,100);replacement.position.x=2;replacement.updateProjectionMatrix();replacement.updateMatrixWorld();state.camera=replacement;stateName="ready";notify();
  await new Promise(resolve=>setTimeout(resolve,0));expect(moves).toBe(0);
});

test("host-only pointer moves cannot replay as R3F scene hover", async () => {
  const gate=createWorldPickGateV1(),camera=new PerspectiveCamera(60,1,.1,100);camera.updateProjectionMatrix();camera.updateMatrixWorld();gate.bindView(camera,()=>({left:0,top:0,width:100,height:100}));
  let state:"pending"|"ready"="pending",notify=()=>{},recasts=0;
  gate.register({snapshot:()=>({state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){},subscribe(listener){notify=listener;return()=>{};}});
  gate.bindRecast(()=>recasts++);gate.allow("onPointerMove",{clientX:50,clientY:50,pointerId:7,buttons:0} as PointerEvent);
  state="ready";notify();await new Promise(resolve=>setTimeout(resolve,0));expect(recasts).toBe(0);
});

test("a double-click cannot reuse a suppressed first click, while two fresh clicks work", () => {
  const gate=createWorldPickGateV1(),camera=new PerspectiveCamera(60,1,.1,100);camera.updateProjectionMatrix();camera.updateMatrixWorld();gate.bindView(camera,()=>({left:0,top:0,width:100,height:100}));
  let state:"pending"|"ready"="pending";
  gate.register({snapshot:()=>({state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){}});
  const e=()=>({clientX:50,clientY:50,pointerId:7} as PointerEvent);
  expect(gate.allow("onPointerDown",e())).toBe(false);state="ready";expect(gate.allow("onClick",e())).toBe(false);
  expect(gate.allow("onPointerDown",e())).toBe(true);expect(gate.allow("onClick",e())).toBe(true);expect(gate.allow("onDoubleClick",e())).toBe(false);
  for(let i=0;i<2;i++){expect(gate.allow("onPointerDown",e())).toBe(true);expect(gate.allow("onClick",e())).toBe(true);}
  expect(gate.allow("onDoubleClick",e())).toBe(true);
});

test("an ambiguous click remains fenced while another pointer has a blocked press", () => {
  const gate=createWorldPickGateV1(),camera=new PerspectiveCamera(60,1,.1,100);camera.updateProjectionMatrix();camera.updateMatrixWorld();gate.bindView(camera,()=>({left:0,top:0,width:100,height:100}));
  let state:"pending"|"ready"="pending";
  gate.register({snapshot:()=>({state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){}});
  const e=(pointerId:number)=>({clientX:50,clientY:50,pointerId} as PointerEvent);
  expect(gate.allow("onPointerDown",e(1))).toBe(false);expect(gate.allow("onPointerDown",e(2))).toBe(false);
  state="ready";expect(gate.allow("onClick",e(1))).toBe(false);expect(gate.allow("onClick",e(-1))).toBe(false);
});

test("a press becomes fenced when an uncaptured drag encounters a pending surface", () => {
  const gate=createWorldPickGateV1(),camera=new PerspectiveCamera(60,1,.1,100);camera.updateProjectionMatrix();camera.updateMatrixWorld();gate.bindView(camera,()=>({left:0,top:0,width:100,height:100}));
  let state:"pending"|"ready"="ready";
  gate.register({snapshot:()=>({state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){}});
  const e=()=>({clientX:50,clientY:50,pointerId:7,buttons:1} as PointerEvent);
  expect(gate.allow("onPointerDown",e())).toBe(true);state="pending";expect(gate.allow("onPointerMove",e())).toBe(false);
  state="ready";expect(gate.allow("onPointerUp",e())).toBe(false);expect(gate.allow("onClick",e())).toBe(false);
});
