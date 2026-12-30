import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const appFile=resolve(root,"app.ts"),renderFile=resolve(root,"render.ts"),indexFile=resolve(root,"index.html");
function replace(input:string,a:string,b:string):string{if(input.split(a).length!==2)throw Error("Surface edges anchor: "+a.slice(0,100));return input.replace(a,b);}
export function surfaceEdgesIndexSource(input:string):string{return replace(input,'              <button type="button" id="wireframe" aria-pressed="false" disabled></button>','              <button type="button" id="wireframe" aria-pressed="false" disabled></button>\n              <button type="button" id="surface-edges" aria-pressed="true" disabled></button>');}
export function surfaceEdgesRenderSource(input:string):string{
 input=replace(input,'  wireframe?: boolean;\n  width: number;','  wireframe?: boolean;\n  surfaceEdges?: boolean;\n  width: number;');
 input=replace(input,'  { pixelRatio, selected, wireframe }: Pick<Frame, "pixelRatio" | "selected" | "wireframe">,','  { pixelRatio, selected, wireframe, surfaceEdges }: Pick<Frame, "pixelRatio" | "selected" | "wireframe" | "surfaceEdges">,');
 return replace(input,'    context.stroke();\n    if (paint.opacity > 0) pickIndex?.add(painted, points);',`    if (wireframe || surfaceEdges !== false) context.stroke();
    else if (highlight && paint.opacity > 0) {
      context.save();
      context.globalAlpha = paint.opacity * 0.3;
      context.fillStyle = "#ffd784";
      context.fill();
      context.restore();
    }
    if (paint.opacity > 0) pickIndex?.add(painted, points);`);
}
export function surfaceEdgesAppSource(input:string):string{
 input=replace(input,'    wireframe: "Wireframe",','    wireframe: "Wireframe",\n    surfaceEdges: "Surface edges",');
 input=replace(input,'    wireframe: "Drahtmodell",','    wireframe: "Drahtmodell",\n    surfaceEdges: "Oberflächenkanten",');
 input=replace(input,'const wireframeToggle = element<HTMLButtonElement>("wireframe");','const wireframeToggle = element<HTMLButtonElement>("wireframe");\nconst surfaceEdgesToggle = element<HTMLButtonElement>("surface-edges");');
 input=replace(input,'let wireframe = false;','let wireframe = false;\nlet surfaceEdges = true;');
 input=replace(input,'  wireframeToggle.setAttribute("aria-pressed", String(wireframe));','  wireframeToggle.setAttribute("aria-pressed", String(wireframe));\n  surfaceEdgesToggle.disabled = wireframeToggle.disabled;\n  surfaceEdgesToggle.setAttribute("aria-pressed", String(surfaceEdges));');
 input=replace(input,'  wireframeToggle.textContent = text.wireframe;','  wireframeToggle.textContent = text.wireframe;\n  surfaceEdgesToggle.textContent = text.surfaceEdges;');
 input=replace(input,'wireframeToggle.onclick = () => {','surfaceEdgesToggle.onclick = () => {\n  if (surfaceEdgesToggle.disabled) return;\n  surfaceEdges = !surfaceEdges;\n  updateControls();\n  scheduleDraw();\n};\nwireframeToggle.onclick = () => {');
 return replace(input,'pickIndex, section, wireframe:input.wireframe,','pickIndex, section, wireframe:input.wireframe, surfaceEdges,');
}
export function register(){const pins=new Map([[appFile,'4a2d0a0ccdc35c68eea57885610ded8e14c1acd1cb62482bc02e864ada197c66'],[renderFile,'3b2604052f9523d4fb2e9d41e0c52e92078132145ac48c85af72dd2c69bafaf9'],[indexFile,'7ef081e613b630c97bed708e1adb37a8593878aa68b612f1a7c4d37c8273c010']]);const read=(path:string)=>{const source=readFileSync(path,'utf8');if(createHash('sha256').update(source).digest('hex')!==pins.get(path))throw Error('Surface edges preimage changed: '+path);return source;};read(indexFile);const sources=new Map([[appFile,surfaceEdgesAppSource(read(appFile))],[renderFile,surfaceEdgesRenderSource(read(renderFile))]]);plugin({name:'surface-edges',setup(build){for(const [path,content] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents:content,loader:'ts',resolveDir:dirname(path)}));}}});}
