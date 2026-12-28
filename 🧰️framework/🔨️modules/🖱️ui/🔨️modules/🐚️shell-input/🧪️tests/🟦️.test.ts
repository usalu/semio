import {expect,test} from "vitest";
import {activeShellRoot,registerShellActivityRoot,shellInputLayersV1,shellInputRootV1,shellOwnsInputV1,subscribeShellActivityV1} from "../🟦️.ts";
import fixture from "./🔣️.json";

test("shell layers stay with the innermost input owner",()=>{
 const left=document.createElement("section"),nested=document.createElement("section"),right=document.createElement("section"),outside=document.createElement("div");
 const targets={left,nested,right,outside,page:document.body};document.body.append(left,right,outside);left.append(nested);
 for(const [name,root] of Object.entries({left,nested,right,outside})){const layer=document.createElement("div");layer.dataset.layer=name;root.append(layer);}
 let changes=0;const unsubscribe=subscribeShellActivityV1(()=>changes++),releases=[left,nested,right].map(registerShellActivityRoot);
 try{
  expect(activeShellRoot()).toBe(left);
  for(const row of fixture.cases){const target=targets[row.target as keyof typeof targets];expect(shellInputLayersV1(target,"[data-layer]").map(el=>el.dataset.layer),row.target).toEqual(row.layers);}
  expect(shellOwnsInputV1(left,nested)).toBe(false);expect(shellOwnsInputV1(nested,nested)).toBe(true);expect(shellInputRootV1(outside)).toBeNull();
  right.dispatchEvent(new Event("pointerdown",{bubbles:true}));expect(activeShellRoot()).toBe(right);expect(shellOwnsInputV1(right,document.body)).toBe(true);expect(shellOwnsInputV1(left,document.body)).toBe(false);expect(changes).toBeGreaterThan(0);
 }finally{releases.forEach(release=>release());unsubscribe();left.remove();right.remove();outside.remove();}
 expect(activeShellRoot()).toBeNull();
});

test("duplicate registrations retain ownership until the last release",()=>{
 const root=document.createElement("div");document.body.append(root);const first=registerShellActivityRoot(root),second=registerShellActivityRoot(root);
 try{first();first();expect(activeShellRoot()).toBe(root);second();expect(activeShellRoot()).toBeNull();}finally{first();second();root.remove();}
});
