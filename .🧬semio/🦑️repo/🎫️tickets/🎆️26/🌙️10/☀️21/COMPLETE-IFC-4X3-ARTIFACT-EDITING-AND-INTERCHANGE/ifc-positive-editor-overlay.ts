/** 🧩 Composes a guarded positive texture editor candidate without ordinary writes. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
export const renderPath=resolve(dirname(appPath),"render.ts");
const relativeImport=(name:string)=>{const value=relative(dirname(appPath),resolve(import.meta.dirname,name)).replaceAll("\\","/");return value.startsWith(".")?value:"./"+value;};
/** 🔒 Requires the original unique anchors and keeps all edits in the returned virtual map. */
export function positiveEditorUpdates(base:ReadonlyMap<string,string>):Map<string,string>{
 const result=new Map(base);let app=result.get(appPath)??readFileSync(appPath,"utf8"),render=result.get(renderPath)??readFileSync(renderPath,"utf8");
 const replace=(body:string,before:string,after:string)=>{assert.equal(body.split(before).length,2,before);return body.replace(before,()=>after);};
 const appImport=`import {createPositiveEditorBridge} from "${relativeImport("ifc-positive-editor-bridge.ts")}";
import {provePositiveTypeTexture} from "${relativeImport("ifc-positive-preview-proof.ts")}";
`;
 app=appImport+app;
 app=replace(app,"type FrameInput={","const positiveEditorPreviews=new WeakMap<Preview,NonNullable<ReturnType<typeof createPositiveEditorBridge>>>();\ntype FrameInput={");
 app=replace(app,"if (view.textures?.size) parts.push(text.typeTexture);","if (view.textures?.size || positiveEditorPreviews.get(view)?.current()) parts.push(text.typeTexture);");
 app=replace(app,`  const render = (target: CanvasRenderingContext2D, interruptible: boolean) => reusable
    ? paintPreviewFaces(target, reusable.faces, settings)
    : drawPreview(target, settings, interruptible, projection.project, intermediate);`,`  const positive=positiveEditorPreviews.get(view)?.frame(settings,()=>sameFrameInput(input,frameInput()));
  const paintSettings={...settings,positive};
  const render = (target: CanvasRenderingContext2D, interruptible: boolean) => reusable
    ? paintPreviewFaces(target, reusable.faces, paintSettings)
    : drawPreview(target, paintSettings, interruptible, projection.project, intermediate);`);
 app=replace(app,"&&!view.textures?.size){","&&!view.textures?.size&&!positive){");
 const marker="    activateTypePreview(current, id, view);\n    if (!current.hasTextureMaps && meshes.length";
 app=replace(app,marker,`    activateTypePreview(current, id, view);
    if(current.hasTextureMaps&&meshes.length===1&&meshes[0]!.indices.length<=96&&current.original.size<=64*1024){
      const original=current.original,revision=source.history?.revision??0,mesh=meshes[0]!;
      const live=()=>!control.signal.aborted&&model===current&&current.source===source&&current.original===original&&editIdentity===edit&&(source.history?.revision??0)===revision&&entity.value===id&&current.entities.get(id)===slot&&current.typePreview?.view===view;
      void (async()=>{try{const text=await texturePreviewSource(original,control,source.history).read();if(!text||!live()||new TextEncoder().encode(text).byteLength>64*1024)return;const authority=await provePositiveTypeTexture(text,mesh,{signal:control.signal,isCurrent:live});if(!authority||!live())return;const bridge=createPositiveEditorBridge(mesh,authority);if(!bridge||!live())return;positiveEditorPreviews.set(view,bridge);invalidatePreviewFrame();modelStatus();scheduleDraw();}catch{}})();
    }
    if (!current.hasTextureMaps && meshes.length`);
 render=replace(render,"cornerOffset: number; uv?: [Texel, Texel, Texel] };","cornerOffset: number; uv?: [Texel, Texel, Texel]; positiveFace?: boolean };");
 render=replace(render,"  retainSourceVertices?: boolean;","  retainSourceVertices?: boolean;\n  positive?: {mesh:IfcTriangleMesh;texture:ViewTexture;select:(face:PreviewFace)=>{texture:ViewTexture;uv?:[Texel,Texel,Texel]}|undefined};");
 render=replace(render,"const { pixelRatio, identify, pickIndex, section, width, height, wireframe, retainSourceVertices, view: { meshes, textures, meshBounds } } = frame;","const { pixelRatio, identify, pickIndex, section, width, height, wireframe, retainSourceVertices, positive, view: { meshes, textures, meshBounds } } = frame;");
 render=replace(render,"const texture = wireframe ? undefined : textures?.get(mesh);","const texture = wireframe ? undefined : positive?.mesh===mesh ? positive.texture : textures?.get(mesh);");
 assert.equal(render.split("cornerOffset: index").length,4);render=render.replaceAll("cornerOffset: index","cornerOffset: index, positiveFace: positive?.mesh===mesh");
 assert.equal(render.split("if(retainSourceVertices)rememberOriginal").length,4);render=render.replaceAll("if(retainSourceVertices)rememberOriginal","if(retainSourceVertices||positive?.mesh===mesh)rememberOriginal");
 render=replace(render,"{ pixelRatio, selected, wireframe, surfaceEdges }: Pick<Frame, \"pixelRatio\" | \"selected\" | \"wireframe\" | \"surfaceEdges\">,","{ pixelRatio, selected, wireframe, surfaceEdges, positive }: Pick<Frame, \"pixelRatio\" | \"selected\" | \"wireframe\" | \"surfaceEdges\" | \"positive\">,");
 render=replace(render,"  for (const { points, paint, target, texture, cornerOffset, uv } of faces) {","  for (const face of faces) {\n    let { points, paint, target, texture, cornerOffset, uv } = face;\n    if(face.positiveFace){const admitted=positive?.select(face);texture=admitted?.texture;uv=admitted?.uv;}");
 result.set(appPath,app);result.set(renderPath,render);return result;
}
