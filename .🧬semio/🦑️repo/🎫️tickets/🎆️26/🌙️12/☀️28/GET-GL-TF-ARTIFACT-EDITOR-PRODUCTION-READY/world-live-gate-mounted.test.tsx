import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { Box3, Matrix4, Mesh, PerspectiveCamera, Raycaster, Vector2, Vector3 } from "three";
import { events } from "@react-three/fiber";
import { createWorldPickGateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🛑️pick-gate/🟦️.ts";
import { WorldPickGateContext, useWorldPickGateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🛑️pick-gate/🟦️.tsx";
import { worldCanvasActorEventsV1 } from "../../../../../../../🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🎬️canvas/🛑️events/🟦️.ts";

test("mounted React host and connected R3F manager share native decision without blocking orbit", async () => {
  const dom = new JSDOM("<div id='root'></div>", { pretendToBeVisual: true });
  Object.assign(globalThis, { window: dom.window, document: dom.window.document, Element: dom.window.Element, IS_REACT_ACT_ENVIRONMENT: true });
  const React = await import("react"); const { createRoot } = await import("react-dom/client");
  const calls: string[] = [], gate = createWorldPickGateV1();
  const camera = new PerspectiveCamera(60,1,.1,100); camera.updateProjectionMatrix(); camera.updateMatrixWorld();
  gate.bindView(camera, () => ({left:0,top:0,width:100,height:100}));
  let stateName: "pending" | "ready" = "pending", notify = () => {};
  gate.register({snapshot: () => ({state:stateName,generation:1,current:true,bounds:new Box3(new Vector3(-1,-1,-3),new Vector3(1,1,-2)),matrixWorld:new Matrix4(),fallback:false}),start(){},subscribe(listener) { notify = listener; return () => {}; }});
  const state: any = { camera, raycaster: new Raycaster(), pointer: new Vector2(), size:{width:100,height:100}, internal:{interaction:[],hovered:new Map(),capturedMap:new Map(),initialClick:[0,0],initialHits:[],lastEvent:{current:null}}, onPointerMissed:()=>calls.push("miss") };
  state.set=(f:any)=>Object.assign(state,typeof f==="function"?f(state):f);
  const store:any={getState:()=>state,setState:state.set};
  const manager=worldCanvasActorEventsV1(gate)(store) as ReturnType<typeof events>; state.events=manager;
  const rear = new Mesh(); rear.raycast = (r,hits)=>hits.push({distance:5,point:r.ray.at(5,new Vector3()),object:rear});
  (rear as any).__r3f={root:store,eventCount:4,handlers:{onPointerOver:()=>calls.push("rear-over"),onPointerOut:()=>calls.push("rear-out"),onPointerDown:()=>calls.push("rear-down"),onClick:()=>calls.push("rear-click")}};
  state.internal.interaction=[rear];
  function Surface() {
    const owner=useWorldPickGateV1(); const ref=React.useRef<HTMLDivElement>(null);
    React.useEffect(()=>{const el=ref.current!;manager.connect!(el);const orbit=(e:Event)=>{if((e as MouseEvent).altKey)calls.push("orbit");};el.addEventListener("pointerdown",orbit);return()=>{manager.disconnect!();el.removeEventListener("pointerdown",orbit);};},[]);
    return <div onPointerDown={e=>{if(owner!.allow("onPointerDown",e.nativeEvent))calls.push("host-down");}}><div ref={ref} data-source="" /></div>;
  }
  const root=createRoot(document.getElementById("root")!);
  await React.act(async()=>{root.render(<WorldPickGateContext.Provider value={gate}><Surface/></WorldPickGateContext.Provider>);});
  const el=document.querySelector("[data-source]")!;
  const emit=(type:string,altKey=false)=>{const event=new dom.window.MouseEvent(type,{bubbles:true,clientX:50,clientY:50,altKey});Object.defineProperties(event,{pointerId:{value:7},offsetX:{value:50},offsetY:{value:50}});el.dispatchEvent(event);};
  try {
    await React.act(async()=>{emit("pointerdown");emit("pointerup");emit("click");emit("pointerdown",true);});
    expect(calls).toEqual(["orbit"]);
    stateName="ready";
    await React.act(async()=>{emit("pointerdown");emit("click");});
    expect(calls).toEqual(["orbit","rear-down","host-down","rear-click"]);
    await React.act(async()=>{emit("pointermove");});
    expect(calls.at(-1)).toBe("rear-over");
    stateName="pending";
    await React.act(async()=>{emit("pointermove");});
    expect(calls.at(-1)).toBe("rear-out");
    stateName="ready";
    await React.act(async()=>{notify(); await new Promise(resolve=>setTimeout(resolve,10));});
    expect(calls.at(-1)).toBe("rear-over");
  } finally {await React.act(async()=>root.unmount());dom.window.close();}
});
