const path=require("node:path"),fs=require("node:fs");
const code=fs.readFileSync(path.join(__dirname,"menu-browser.cjs"),"utf8");
const {window}=new (require("jsdom").JSDOM)("<!doctype html><body><main></main></body>",{pretendToBeVisual:true});
for(const k of ["window","document","Node","NodeFilter","Element","HTMLElement","SVGElement","SVGSVGElement","KeyboardEvent","HTMLInputElement","HTMLTextAreaElement","MutationObserver","getComputedStyle","requestAnimationFrame","cancelAnimationFrame"])globalThis[k]=window[k];
const prefix=code.slice(0,code.indexOf("async function main()"));
const render=code.slice(code.indexOf("   const cache="),code.indexOf("  },{modules,entry,row}"));
const setup=render.slice(0,render.indexOf("   const items="));
const React=require("react"),{render:mount,fireEvent:fire,cleanup}=require("@testing-library/react");
const harness=setup.replace("const cache={};",'const cache={react:require("react"),"react/jsx-runtime":require("react/jsx-runtime"),"react-dom":require("react-dom")};');
const Menu=Function("require",prefix+harness+"return get(entry).ContextMenuController")(require);
const failures=[];
for(const test of JSON.parse(fs.readFileSync("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖱️ContextMenu/🧪️tests/🧩️component/ownership.json","utf8"))){
 const menu=id=>React.createElement(Menu,{open:true,position:{x:10,y:10},items:[{id,label:id}],title:id,onOpenChange:()=>{}});
 const view=mount(React.createElement(React.Fragment,null,menu("left"),menu("right"),React.createElement("button",null,"Outside")));
 const target=test.origin==="window"?window:test.origin==="outside"?view.getByRole("button"):view.getByRole("menu",{name:test.origin});
 const event=new window.KeyboardEvent("keydown",{key:"ArrowDown",bubbles:true,cancelable:true,isComposing:test.composing});
 if(test.handled)event.preventDefault();
 fire(target,event);
 const active=Array.from(document.querySelectorAll("[data-context-menu-path][data-active]"),x=>x.id);
 if(active.join()!==(test.owner||""))failures.push([test,active]);
 cleanup();
}
console.log("Routing failures",failures);
Function("require",prefix+"const row=JSON.parse(read(fixture))[0];"+render)(require);
setTimeout(async()=>{
 const {fireEvent,waitFor}=require("@testing-library/dom");
 const rows=()=>Array.from(document.querySelectorAll("[role=menuitem]"));
 fireEvent.click(rows()[0]);
 await waitFor(()=>assertCount(19));
 function assertCount(n){if(rows().length!==n)throw Error(String(rows().length))}
 const joined=rows().filter(x=>x.hasAttribute("data-shared-border-cell"));
 console.log(joined.length,"of",rows().length,"rows joined");
 process.exit(!failures.length&&joined.length===rows().length?0:1);
},110);
