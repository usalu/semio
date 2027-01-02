import { expect, test } from "bun:test";
import { events } from "@react-three/fiber";
import { Box3, BufferGeometry, Float32BufferAttribute, Matrix4, Mesh, MeshBasicMaterial, PerspectiveCamera, Raycaster, Vector2, Vector3 } from "three";
import { SurfaceByteBudget, SurfacePreparationOwner } from "./surface-preparation-owner.ts";
import { pendingSurfacePreflight } from "./pending-surface-preflight.ts";
import { createWorldPickGateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🛑️pick-gate/🟦️.ts";
import { worldCanvasActorEventsV1 } from "../../../../../../../🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/🛑️events/🟦️.ts";
import fixture from "./surface-worker-ingress-fixture.json";

test("exact preparation lease gates real R3F ingress, then admits a fresh front hit", async () => {
  const calls: string[] = [], source = new EventTarget();
  const camera = new PerspectiveCamera(60, 1, .1, 100); camera.updateProjectionMatrix(); camera.updateMatrixWorld();
  const state: any = { camera, raycaster: new Raycaster(), pointer: new Vector2(), size: { width: 100, height: 100 }, internal: { interaction: [], hovered: new Map(), capturedMap: new Map(), initialClick: [0, 0], initialHits: [], lastEvent: { current: null } }, onPointerMissed: () => calls.push("miss") };
  state.set = (fn: any) => Object.assign(state, typeof fn === "function" ? fn(state) : fn);
  const store: any = { getState: () => state, setState: state.set };
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(fixture.positions, 3));
  geometry.setIndex(fixture.indices);
  geometry.addGroup(0, 3, 0);
  const material = new MeshBasicMaterial(), front = new Mesh(geometry, material), rear = new Mesh();
  const budget = new SurfaceByteBudget(1024 * 1024), owner = new SurfacePreparationOwner(budget);
  const lease = { id: "front", revision: 1 };
  let pose = 1, consumer = 1, activeLease = lease, ready: Awaited<ReturnType<typeof owner.prepare>> | null = null;
  let resume!: () => void, sampled!: () => void;
  const held = new Promise<void>(resolve => { resume = resolve; });
  const entered = new Promise<void>(resolve => { sampled = resolve; });
  let preparing: Promise<Awaited<ReturnType<typeof owner.prepare>>> | null = null;
  let phase: "idle" | "pending" | "ready" | "failed" = "idle";
  const listeners = new Set<() => void>();
  const cached = new Box3(new Vector3(...fixture.bounds.slice(0, 3) as [number, number, number]), new Vector3(...fixture.bounds.slice(3) as [number, number, number]));
  const gate = createWorldPickGateV1();
  gate.bindView(camera, () => ({ left: 0, top: 0, width: 100, height: 100 }));
  gate.register({
    snapshot: () => ({ bounds: cached, matrixWorld: new Matrix4(), state: phase, generation: 1, current: activeLease === lease && pose === 1 && consumer === 1, fallback: false }),
    start() {
      if (phase !== "idle") return;
      phase = "pending";
      preparing = owner.prepare(lease, front, { poseRevision: () => pose, consumerRevision: () => consumer, chunk: 1, maximumBytes: 1024, timeoutMs: 10000, yieldStep: () => { sampled(); return held; } }).then(index => {
        if (activeLease === lease) { ready = index; phase = "ready"; } else index.dispose();
        for (const listener of listeners) listener();
        return index;
      });
    },
    subscribe(listener) { listeners.add(listener); return () => { listeners.delete(listener); }; },
  });
  const manager = worldCanvasActorEventsV1(gate)(store) as ReturnType<typeof events>; state.events = manager;
  front.raycast = (ray, hits) => {
    if (!ready) return;
    const r = ray.ray;
    const hit = ready.cast({ origin: r.origin.toArray() as [number, number, number], direction: r.direction.toArray() as [number, number, number], sides: 0, near: ray.near, far: ray.far });
    if (hit) hits.push({ distance: hit.distance, point: new Vector3(...hit.point), object: front, faceIndex: hit.faceIndex });
  };
  rear.raycast = (ray, hits) => hits.push({ distance: 5, point: ray.ray.at(5, new Vector3()), object: rear });
  (front as any).__r3f = { root: store, eventCount: 3, handlers: {
    onPointerMove: (event: any) => { calls.push("front-move"); event.stopPropagation(); },
    onPointerDown: (event: any) => { calls.push("front-down"); event.stopPropagation(); },
    onClick: (event: any) => { calls.push("front-click"); event.stopPropagation(); },
  } };
  (rear as any).__r3f = { root: store, eventCount: 3, handlers: { onPointerMove: () => calls.push("rear-move"), onPointerDown: () => calls.push("rear-down"), onClick: () => calls.push("rear-click") } };
  state.internal.interaction = [front, rear];
  manager.connect!(source as never);
  const emit = (type: string) => {
    const event = new Event(type); Object.assign(event, { pointerId: 7, offsetX: fixture.pointer[0], offsetY: fixture.pointer[1], clientX: fixture.pointer[0], clientY: fixture.pointer[1], buttons: 0 });
    source.dispatchEvent(event); return event;
  };
  try {
    emit("pointermove");
    await entered;
    expect(budget.used).toBeGreaterThan(0);
    emit("pointerdown"); emit("pointerup");
    expect(calls).toEqual([]);
    resume();
    const index = await preparing!;
    emit("click");
    expect(calls).toEqual([]);
    expect(calls).toEqual([]);
    emit("pointermove"); emit("pointerdown"); emit("click");
    expect(calls).toEqual(["front-move", "front-down", "front-click"]);
    const hit = index.cast({ origin: [0, 0, 0], direction: [0, 0, -1], sides: 0, near: .1, far: 100 });
    const oracle = new Raycaster(new Vector3(0, 0, 0), new Vector3(0, 0, -1), .1, 100);
    const direct: any[] = []; Mesh.prototype.raycast.call(front, oracle, direct);
    expect(hit?.distance).toBeCloseTo(direct[0].distance);
    camera.position.x = 1; camera.updateMatrixWorld();
    consumer++; activeLease = { id: "front", revision: 2 }; owner.cancel(lease);
    const stale = new Event("pointerdown"); Object.assign(stale, { clientX: 50, clientY: 50, pointerId: 7 });
    expect(gate.allow("onPointerDown", stale as PointerEvent)).toBe(false);
    expect(budget.used).toBe(0);
    expect(() => index.cast({ origin: [0, 0, 0], direction: [0, 0, -1], sides: 0, near: .1, far: 100 })).toThrow();
  } finally { resume(); owner.dispose(); geometry.dispose(); material.dispose(); manager.disconnect?.(); }
});

test("cancelled preparation retires actual owner reservation and does not replay hover", async () => {
  const camera = new PerspectiveCamera(60,1,.1,100); camera.updateProjectionMatrix();camera.updateMatrixWorld();
  const geometry = new BufferGeometry();geometry.setAttribute("position",new Float32BufferAttribute(fixture.positions,3));geometry.setIndex(fixture.indices);geometry.addGroup(0,3,0);
  const material = new MeshBasicMaterial(), mesh = new Mesh(geometry,material), budget = new SurfaceByteBudget(1024*1024), owner = new SurfacePreparationOwner(budget);
  const lease = {id:"cancel",revision:1}, listeners=new Set<()=>void>(); let state:"idle"|"pending"|"failed"="idle", share=0, preparing:Promise<unknown>|null=null, recasts=0, entered!:()=>void;
  const sampled=new Promise<void>(resolve=>{entered=resolve;});
  const gate=createWorldPickGateV1();gate.bindView(camera,()=>({left:0,top:0,width:100,height:100}));gate.bindRecast(()=>{recasts++;});
  gate.register({snapshot:()=>({state,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-2),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:state==="failed",progress:share}),
    start(){state="pending";preparing=owner.prepare(lease,mesh,{poseRevision:()=>1,consumerRevision:()=>1,chunk:1,maximumBytes:1024,timeoutMs:10000,yieldStep:()=>{entered();return new Promise(()=>{});},progress:(_phase,done,total)=>{share=done/total;for(const listener of listeners)listener();}});},
    cancel(){state="failed";for(const listener of listeners)listener();owner.cancel(lease);},subscribe(listener){listeners.add(listener);return()=>{listeners.delete(listener);};}});
  try {
    expect(gate.allow("onPointerMove",{clientX:50,clientY:50,pointerId:7,buttons:0} as PointerEvent)).toBe(false);
    await sampled;expect(gate.progress()).toBeGreaterThan(0);expect(gate.canCancel()).toBe(true);
    gate.cancel();await expect(preparing!).rejects.toMatchObject({name:"AbortError"});
    await new Promise(resolve=>setTimeout(resolve,0));expect(gate.progress()).toBeNull();expect(budget.used).toBe(0);expect(recasts).toBe(0);
  } finally {owner.dispose();geometry.dispose();material.dispose();}
});
