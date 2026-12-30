import React from "react";
import {render,cleanup} from "@semio-tech/ui-react/test";
import {afterEach,expect,it,vi} from "vitest";
import cases from "./scroll-focus-cases.json";
import {revealScrollFocus,useScrollFocus} from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📜️Scrollable/focus.ts";
afterEach(cleanup);
function rect(top:number,bottom:number){return {top,bottom,left:30,right:40,width:10,height:bottom-top,x:30,y:top,toJSON(){}}}
for(const row of cases)it(row.id,()=>{
 const view=render(<div data-testid="port"><button>focus</button></div>),port=view.container.querySelector("[data-testid=port]") as HTMLElement,button=view.getByRole("button");
 Object.defineProperties(port,{clientHeight:{value:100},clientWidth:{value:100},clientTop:{value:0},clientLeft:{value:0}});
 port.style.scrollPaddingBlockStart="20px";port.style.scrollPaddingBlockEnd="10px";
 port.getBoundingClientRect=()=>({...rect(0,100),left:0,right:100,width:100});
 button.getBoundingClientRect=()=>rect(row.top,row.bottom);
 button.focus();port.scrollTop=100;revealScrollFocus(port);expect(port.scrollTop).toBe(100+row.delta);
});
it("hooks only the enabled scrollport",()=>{
 let enabled=true;function Host(){const ref=React.useRef<HTMLDivElement>(null);useScrollFocus(ref,enabled);return <div ref={ref} data-testid="port"><button>focus</button></div>}
 const view=render(<Host/>),port=view.container.querySelector("[data-testid=port]") as HTMLElement,button=view.getByRole("button");
 Object.defineProperties(port,{clientHeight:{value:100},clientWidth:{value:100},clientTop:{value:0},clientLeft:{value:0}});
 port.getBoundingClientRect=()=>({...rect(0,100),left:0,right:100,width:100});button.getBoundingClientRect=()=>rect(110,120);
 button.focus();expect(port.scrollTop).toBe(20);button.blur();enabled=false;view.rerender(<Host/>);port.scrollTop=0;button.focus();expect(port.scrollTop).toBe(0);
});

it("uses percentage padding and accepts focused SVG",()=>{
 const view=render(<div data-testid="port"/>),port=view.container.querySelector("[data-testid=port]") as HTMLElement;
 Object.defineProperties(port,{clientHeight:{value:200},clientWidth:{value:100},clientTop:{value:0},clientLeft:{value:0}});
 port.style.scrollPaddingBlockStart="25%";port.getBoundingClientRect=()=>({...rect(0,200),left:0,right:100,width:100});
 const svg=document.createElementNS("http://www.w3.org/2000/svg","svg");svg.setAttribute("tabindex","0");port.append(svg);svg.getBoundingClientRect=()=>rect(40,45);
 svg.focus();expect(document.activeElement).toBe(svg);port.scrollTop=100;revealScrollFocus(port);expect(port.scrollTop).toBe(90);
});
