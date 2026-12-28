import * as React from "react";
import { render, cleanup } from "@testing-library/react";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, it } from "vitest";
import { singleTreeLeaf } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/🟦️.tsx";
import { Panel } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🟦️.tsx";

import { measureWindowFrameMetrics } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/🟦️.tsx";
import { createWindowFrameGeometry } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔲️WindowFrame/🟦️.tsx";

const native = createRequire(import.meta.url);
const { chromium } = native("playwright");
const { compile } = native("@tailwindcss/node");
const root = resolve(import.meta.dirname,"../../../../../../../🧰️framework/🔨️modules/🖱️ui");
const tabs = [{ kind: "branch", id: "commands", name: "Commands", icon: () => null, children: ["edit","arrange","layout"].map(id=>singleTreeLeaf({id,name:id,icon:()=>null,tree:{sections:[{id:"items",items:Array.from({length:50},(_,i)=>({id:"row"+i,label:"Edit item "+i,actions:[]}))}]}})) }];
it("keeps all headers reachable and scrolls the long body", async()=>{
  Element.prototype.scrollIntoView = () => {};
  const browser = await chromium.launch({channel:"chromium",headless:true});
  try {
    const page = await browser.newPage();
    const base=resolve(root,"🧵️styles");
    const compiler=await compile(readFileSync(resolve(base,"🎨️.css"),"utf8"),{base,onDependency(){}});
    const results=[];
    for(const width of [800,1280]) for(const anchor of ["top-left","top-middle","top-right","bottom-left","bottom-middle","bottom-right"]){
      const view=render(<div className="semio-scope" style={{position:"fixed",inset:"var(--navbar-band-height) 0 var(--footer-band-height)"}}><Panel anchor={anchor} size={300} tabs={tabs} visible tabBarHost="chrome" activeTabPath={["commands","edit"]}/></div>);
      const classes=[...new Set([...view.container.querySelectorAll("*")].flatMap(el=>[...el.classList]))];
      await page.setViewportSize({width,height:800});
      await page.setContent("<!doctype html><html><body>"+view.container.innerHTML+"</body></html>");
      await page.addStyleTag({content:compiler.build(classes)});
      const selector="[data-window-frame],[data-window-frame-chip],[data-slot=window-chrome-cap]";
      const metrics=await page.locator(selector).evaluateAll(nodes=>nodes.map(node=>({rect:node.getBoundingClientRect().toJSON(),width:node.offsetWidth,height:node.offsetHeight})));
      view.container.querySelectorAll(selector).forEach((node,index)=>{
        const {rect,width,height}=metrics[index];
        node.getBoundingClientRect=()=>rect;
        Object.defineProperties(node,{offsetWidth:{value:width},offsetHeight:{value:height}});
      });
      const {safeClearances}=createWindowFrameGeometry(measureWindowFrameMetrics(view.container.querySelector("[data-slot=window-chrome-stack]")));
      const row=await page.evaluate(insets=>{
        if(document.querySelector("[data-slot=pane-fault]")) throw new Error("Panel rendering failed");
        const el=s=>document.querySelector(s);
        const box=s=>el(s).getBoundingClientRect();
        const cap=box('[data-slot=window-chrome-cap]');
        const stack=el('[data-slot=window-chrome-stack]');
        for(const edge of ["top","bottom"]) stack.style.setProperty("--window-frame-"+edge+"-clearance",insets[edge]+"px");
        const scroller=el('[data-slot=panel-body-stack] > [data-slot=scroll-area]');
        const p=box('[data-slot=panel]');
        const children=[...document.querySelectorAll("[role=tab]")];
        const shown=children.every(tab=>{const r=tab.getBoundingClientRect();return r.height>0 && r.top>=p.top-1 && r.bottom<=p.bottom+1 && tab.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))});
        const items=scroller.querySelectorAll('[data-slot=tree-item-row]');
        scroller.scrollTop=0;
        const first=items[0].getBoundingClientRect();
        scroller.scrollTop=scroller.scrollHeight;
        const last=items[items.length-1].getBoundingClientRect();
        const clearance=cap.y<400?first.top-cap.bottom:cap.top-last.bottom;
        return {clearance,panel:[p.x,p.y,p.width,p.height],cap:[cap.y,cap.height],shown,children:children.length,scroll:scroller && [scroller.clientHeight,scroller.scrollHeight],width:innerWidth};
      },safeClearances);
      results.push({anchor,...row});
      cleanup();
    }
    const failures=results.filter(({clearance,shown,children,scroll,panel:[x,y,w,h],width})=>clearance< -1 || !shown || children!==3 || x< -1 || x+w>width+1 || y< -1 || y+h>801 || w<299 || w>width*0.9+1 || !scroll || scroll[0]<=0 || scroll[1]<=scroll[0]);
    console.log("Geometry",JSON.stringify(results[0]),JSON.stringify(results.at(-1)),failures.length);
    expect(failures).toEqual([]);
  } finally {await browser.close()}
});
