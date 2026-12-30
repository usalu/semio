/** ⌨️ Verifies the measurement shortcut focus, scope and repeat behavior. */
import { expect,test } from "bun:test";
import { JSDOM } from "jsdom";
import { resolve } from "node:path";
import cases from "./ifc-measurement-keys-cases.json";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const prototype=resolve(root,"🧪️prototype");
const {window}=new JSDOM(await Bun.file(resolve(prototype,"index.html")).text(),{url:"http://localhost/",pretendToBeVisual:true});
const browserGlobals=["window","document","navigator","Element","HTMLElement","HTMLButtonElement","HTMLInputElement","HTMLSelectElement","HTMLTextAreaElement","HTMLFormElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"] as const;
for(const name of browserGlobals) Object.defineProperty(globalThis,name,{configurable:true,value:window[name]});
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});

const button=(name:string)=>window.document.getElementById(name) as HTMLButtonElement;
const canvas=window.document.getElementById("view") as HTMLCanvasElement;
const measure=button("measure"), center=button("measure-center");
const key=(target:HTMLElement, name:string, modifiers:KeyboardEventInit={})=>{
  const event=new window.KeyboardEvent("keydown",{key:name,bubbles:true,cancelable:true,...modifiers});
  target.dispatchEvent(event);
  return event.defaultPrevented;
};

test("measurement keyboard actions are available from the active viewport",async()=>{
  try {
    const {activateIfcEditor}=await import(resolve(prototype,"app.ts"));
    const language=window.document.getElementById("language") as HTMLSelectElement;
    language.value="en";
    activateIfcEditor();
    const file=window.document.getElementById("file") as HTMLInputElement;
    const input=await Bun.file(resolve(root,"📚️examples/🎬️demo/🏗️.ifc")).text();
    Object.defineProperty(file,"files",{value:[new File([input],"wall.ifc")]});
    file.dispatchEvent(new window.Event("change",{bubbles:true}));
    for(let i=0;measure.disabled && i<300;i++)await Bun.sleep(10);
    expect(measure.disabled).toBe(false);
    let centerClicks=0;
    center.addEventListener("click",()=>centerClicks++);
    expect(key(canvas,"Enter")).toBe(false);
    measure.click();
    canvas.focus();
    expect(canvas.getAttribute("aria-keyshortcuts")).toBe("Enter Escape");
    for(const entry of cases){
      const target=entry.target==="canvas"?canvas:language;
      expect(key(target,entry.key,entry.modifiers)).toBe(entry.handled);
    }
    expect(centerClicks).toBe(1);
    expect(measure.getAttribute("aria-pressed")).toBe("false");
    expect(canvas.getAttribute("aria-keyshortcuts")).toBeNull();
    expect(window.document.activeElement).toBe(measure);
  } finally {window.close();}
});
