import { afterEach, expect, it } from "vitest";
import fixture from "./🧫️shell-input.json";
import { activeShellRoot, registerShellActivityRoot, shellInputRootV1, shellInputLayersV1, shellOwnsInputV1, subscribeShellActivityV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🐚️shell-input/🟦️.ts";
afterEach(() => { document.body.replaceChildren(); });
it("routes focus, global keys and portals to their owning shell", () => {
 const [a,b]=fixture.shells.map(id=>{const e=document.createElement("section");e.dataset.shellId=id;document.body.append(e);return e;});
 const portal=document.createElement("div"), button=document.createElement("button"); a.append(portal);portal.append(button);
 const changes: (HTMLElement|null)[]=[];const unsubscribe=subscribeShellActivityV1(()=>changes.push(activeShellRoot()));
 const ra=registerShellActivityRoot(a),ra2=registerShellActivityRoot(a),rb=registerShellActivityRoot(b);
 try { expect(activeShellRoot()).toBe(a);b.dispatchEvent(new Event("pointerdown",{bubbles:true}));expect(activeShellRoot()).toBe(b);button.focus();expect(activeShellRoot()).toBe(a);
  expect(shellInputRootV1(button)).toBe(a);expect(shellInputRootV1(document.body)).toBe(a);expect(shellOwnsInputV1(a,button)).toBe(true);expect(shellOwnsInputV1(b,button)).toBe(false);expect(shellOwnsInputV1(a,document.body)).toBe(true);expect(shellOwnsInputV1(b,document.body)).toBe(false);
  ra();expect(activeShellRoot()).toBe(a);ra2();expect(activeShellRoot()).toBe(b);expect(changes).toEqual([a,b,a,b]);
 } finally {ra();ra2();rb();unsubscribe();}
});
it("limits popup layers to the addressed shell and page-wide layers", () => {
 const roots=fixture.shells.map(id=>{const e=document.createElement("section");e.dataset.shellId=id;document.body.append(e);return e;});
 const layers=roots.map((root,i)=>{const e=document.createElement("div");e.dataset.selectBoundary=fixture.shells[i];root.append(e);return e;});
 const global=document.createElement("div");global.dataset.selectBoundary=fixture.globalLayer;document.body.append(global);
 const ra=registerShellActivityRoot(roots[0]),rb=registerShellActivityRoot(roots[1]);
 try {expect(shellInputLayersV1(roots[0],"[data-select-boundary]")).toEqual([layers[0],global]);expect(shellInputLayersV1(roots[1],"[data-select-boundary]")).toEqual([layers[1],global]);expect(shellInputLayersV1(document.body,"[data-select-boundary]")).toEqual([layers[0],global]);}
 finally {ra();rb();}
});
