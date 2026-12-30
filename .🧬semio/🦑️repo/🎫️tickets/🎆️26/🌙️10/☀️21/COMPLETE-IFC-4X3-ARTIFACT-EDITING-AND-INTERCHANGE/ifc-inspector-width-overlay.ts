/** ↔️ Adds a desktop keyboard-adjustable inspector width without changing IFC state. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=resolve(root,"app.ts"),html=resolve(root,"index.html");
const pins=new Map([
  [app,"c073cce891453035c983c6946821dd9e8edddccda3279b27ed9605d7792355e5"],
  [html,"fdddc50dbc00d17f81a26c8394d2a37f72008f62bb1ffe4e054bbfc99ffbaf9f"],
]);
const replace=(s:string,before:string,after:string)=>{
  assert.equal(s.split(before).length,2,before);
  return s.replace(before,()=>after);
};
export function inspectorWidthUpdates():Map<string,string>{
  const read=(file:string)=>{
    const source=readFileSync(file,"utf8");
    assert.equal(createHash("sha256").update(source).digest("hex"),pins.get(file));
    return source;
  };
  let application=replace(read(app),'    wireframe: "Wireframe",','    inspectorWidth: "Inspector width",\n    wireframe: "Wireframe",');
  application=replace(application,'    wireframe: "Drahtmodell",','    inspectorWidth: "Inspektorbreite",\n    wireframe: "Drahtmodell",');
  application=replace(application,'const language = element<HTMLSelectElement>("language");',`const language = element<HTMLSelectElement>("language");
const workspace = element("workspace");
const inspectorWidth = element<HTMLInputElement>("inspector-width");`);
  application=replace(application,'  wireframeToggle.textContent = text.wireframe;',`  wireframeToggle.textContent = text.wireframe;
  element("inspector-width-label").textContent = text.inspectorWidth;`);
  application=replace(application,'window.addEventListener("resize", scheduleDraw);',`const inspectorWidthPreference = "ifc-standalone-inspector-width";
function resizeInspector(): void {
  workspace.style.setProperty("--inspector-width", inspectorWidth.value + "%");
  inspectorWidth.setAttribute("aria-valuetext", inspectorWidth.value + "%");
  scheduleDraw();
}
try {
  const preferred = Number(localStorage.getItem(inspectorWidthPreference));
  if (Number.isInteger(preferred) && preferred >= Number(inspectorWidth.min) && preferred <= Number(inspectorWidth.max)) {
    inspectorWidth.value = String(preferred);
    resizeInspector();
  }
} catch {}
inspectorWidth.oninput = resizeInspector;
inspectorWidth.onchange = () => {
  try { localStorage.setItem(inspectorWidthPreference, inspectorWidth.value); } catch {}
};
window.addEventListener("resize", scheduleDraw);`);
  let markup=replace(read(html),'      @media (min-width: 1000px) {',`      #inspector-size { display: none; }
      @media (min-width: 1000px) {
        #inspector-size { display: flex; flex-direction: row; align-items: center; color: var(--secondary); }
        #inspector-width { min-block-size: 1.75rem; accent-color: var(--accent); }`);
  markup=replace(markup,'minmax(17rem, 28%)','minmax(17rem, var(--inspector-width, 28%))');
  markup=replace(markup,'<div class="workspace">','<div class="workspace" id="workspace">');
  markup=replace(markup,'          <div class="inspector">',`          <div class="inspector">
            <label id="inspector-size"><span id="inspector-width-label"></span> <input type="range" id="inspector-width" min="24" max="48" value="28" aria-valuetext="28%"></label>`);
  return new Map([[app,application],[html,markup]]);
}
