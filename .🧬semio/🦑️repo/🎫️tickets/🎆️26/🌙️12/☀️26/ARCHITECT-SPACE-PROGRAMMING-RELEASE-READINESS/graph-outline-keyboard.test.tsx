import {test,expect} from "bun:test";
import {JSDOM} from "jsdom";
import userEvent from "@testing-library/user-event";
import {act,createElement} from "react";
import {createRoot} from "react-dom/client";
import chunk from "lodash/chunk";
import cases from "./graph-outline-keyboard.json";
import {GraphAccessibleOutline} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/♿️outline/🟦️.tsx";
test("outline opens for keyboard use, pages, and focuses an addressed node",async()=>{
 const dom=new JSDOM("<div id=app></div>"),w=dom.window,old={window:globalThis.window,document:globalThis.document,Element:globalThis.Element,HTMLElement:globalThis.HTMLElement,IS_REACT_ACT_ENVIRONMENT:(globalThis as any).IS_REACT_ACT_ENVIRONMENT};Object.assign(globalThis,{window:w,document:w.document,Element:w.Element,HTMLElement:w.HTMLElement,IS_REACT_ACT_ENVIRONMENT:true});
 const ids=Array.from({length:cases.nodes},(_,i)=>`n${i}`),scene={nodes:ids.map(id=>({id,label:id,x:0,y:0,width:100,height:40,inputs:[],outputs:[]})),edges:[],selection:[],viewport:{x:0,y:0,zoom:1}};
 const labels={nodes:cases.labels.en,wires:"Connections",problems:"Problems",input:"input",output:"output",open:"open",value:"value",result:"result",items:"items",more:"more",previous:"Previous",next:"Next",of:"of",all:"All",kinds:{node:"node"},states:{ok:"ready",queued:"waiting",computing:"computing",error:"error",blocked:"blocked",skipped:"skipped",disabled:"disabled"}};const focused:string[]=[];const root=createRoot(w.document.getElementById("app")!);
 try{await act(async()=>root.render(createElement(GraphAccessibleOutline,{scene,labels,onFocusNode:(id:string)=>focused.push(id)} as any)));
 const toggle=w.document.querySelector<HTMLButtonElement>('[data-graph-outline-toggle]')!;expect(toggle).toBeTruthy();expect(toggle.tabIndex).toBe(0);expect(toggle.getAttribute("aria-expanded")).toBe("false");
 const user=userEvent.setup({document:w.document});await act(async()=>user.tab());expect(w.document.activeElement).toBe(toggle);await act(async()=>user.keyboard("{Enter}"));expect(toggle.getAttribute("aria-expanded")).toBe("true");const panel=w.document.querySelector<HTMLElement>('[data-graph-outline]')!;expect(panel.className).not.toContain("sr-only");
 expect(panel.querySelectorAll("[data-graph-outline-node]").length).toBe(chunk(ids,cases.pageSize)[0]!.length);
 const next=[...panel.querySelectorAll("button")].find(b=>b.textContent==="Next")!;expect(next.tabIndex).toBe(0);next.focus();await act(async()=>user.keyboard("{Enter}"));
 const node=panel.querySelector<HTMLButtonElement>(`[data-graph-outline-node="${cases.selected}"] > button`)!;expect(node.tabIndex).toBe(0);node.focus();await act(async()=>user.keyboard("{Enter}"));expect(focused).toEqual([cases.selected]);
 await act(async()=>toggle.click());expect(toggle.getAttribute("aria-expanded")).toBe("false");expect(panel.className).toContain("sr-only");
 await act(async()=>root.render(createElement(GraphAccessibleOutline,{scene,labels:{...labels,nodes:cases.labels.de},onFocusNode:(id:string)=>focused.push(id)} as any)));expect(toggle.textContent).toBe(cases.labels.de);
 await act(async()=>root.render(createElement(GraphAccessibleOutline,{scene:{...scene,nodes:[]},labels,onFocusNode:(id:string)=>focused.push(id)} as any)));expect(w.document.querySelector("[data-graph-outline-toggle]")).toBeNull();
 }finally{await act(async()=>root.unmount());Object.assign(globalThis,old);w.close();}
});
