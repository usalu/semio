import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const appPath=join(prototype,"app.ts"),htmlPath=join(prototype,"index.html"),buildPath=join(prototype,"build.ts");
const file=resolve(import.meta.dirname,"ifc-axis-lines.ts"),virtual=join(prototype,"axis-preview.ts");
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const sha=(s:string)=>createHash("sha256").update(s).digest("hex");
let app=readFileSync(appPath,"utf8"),html=readFileSync(htmlPath,"utf8");
assert.equal(sha(app),"2549ab3a78b5810022f834229d1a6537838d873af5d99e445aea670aa276de22");
assert.equal(sha(html),"f012e41ab585fa4dd64b7085bb39794cb9b1bd0cdf61c632780da22989403f77");
const change=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
app=change(app,'import { extractIfc4x3Triangles,', 'import {inspectAxisLines,type AxisLine} from "./axis-preview.ts";\nimport { extractIfc4x3Triangles,');
html=change(html,'<button type="button" id="wireframe" aria-pressed="false" disabled></button>','<button type="button" id="reference-axes" aria-pressed="false" aria-describedby="reference-axes-info" disabled></button><span id="reference-axes-info"></span>\n              <button type="button" id="wireframe" aria-pressed="false" disabled></button>');
app=change(app,'    wireframe: "Wireframe",','    referenceAxes: "Show reference axes", axisUnsupported: "Some reference axes are unsupported.", axisEmpty: "No reference axes in this model.", axisLimit: "Too many reference axes to display.", axisStale: "The model changed; try reference axes again.", axisFailed: "Could not display reference axes.", referenceAxesInfo: "Dashed reference axes show through surfaces. Unavailable in section or type views and without body geometry.",\n    wireframe: "Wireframe",');
app=change(app,'    wireframe: "Drahtmodell",','    referenceAxes: "Referenzachsen anzeigen", axisUnsupported: "Einige Referenzachsen werden nicht unterstützt.", axisEmpty: "Dieses Modell enthält keine Referenzachsen.", axisLimit: "Zu viele Referenzachsen für die Anzeige.", axisStale: "Das Modell wurde geändert; versuchen Sie es erneut.", axisFailed: "Referenzachsen konnten nicht angezeigt werden.", referenceAxesInfo: "Gestrichelte Referenzachsen sind durch Oberflächen sichtbar. In Schnitt- und Typansichten sowie ohne Körpergeometrie nicht verfügbar.",\n    wireframe: "Drahtmodell",');
app=change(app,'const wireframeToggle = element<HTMLButtonElement>("wireframe");','const axisToggle = element<HTMLButtonElement>("reference-axes");\nconst wireframeToggle = element<HTMLButtonElement>("wireframe");');
app=change(app,'let wireframe = false;','let axisOn = false;\nlet axisCache: {owner:Model; source:ModelSource; edit:object; lines:AxisLine[]} | undefined;\nlet wireframe = false;');
app=change(app,'type FrameInput={owner:Model;view:Preview;','type FrameInput={axis:typeof axisCache;owner:Model;view:Preview;');
app=change(app,'  wireframeToggle.disabled = locked || opening || !(model?.typePreview?.view ?? placedPreview(model))?.meshes.length;',
`  if(axisCache&&(model!==axisCache.owner||model.source!==axisCache.source||editIdentity!==axisCache.edit)){const redraw=axisOn;axisCache=undefined;axisOn=false;if(redraw)scheduleDraw();}
  axisToggle.disabled=locked||opening||!model||model.source.edition!=="IFC4X3_ADD2"||!!model.typePreview||!!activeSection(model)||!placedPreview(model)?.meshes.length;
  axisToggle.setAttribute("aria-pressed",String(axisOn));
  wireframeToggle.disabled = locked || opening || !(model?.typePreview?.view ?? placedPreview(model))?.meshes.length;`);
app=change(app,'  wireframeToggle.textContent = text.wireframe;','  axisToggle.textContent = text.referenceAxes;\n  element("reference-axes-info").textContent = text.referenceAxesInfo;\n  wireframeToggle.textContent = text.wireframe;');
app=change(app,'return{owner,view,typeId:owner.typePreview?.id,camera:', 'return{axis:axisOn&&!owner.typePreview&&!activeSection(owner)&&!!view.meshes.length&&axisCache?.owner===owner&&axisCache.source===owner.source&&axisCache.edit===editIdentity?axisCache:undefined,owner,view,typeId:owner.typePreview?.id,camera:');
app=change(app,'return !!a&&!!b&&a.owner===b.owner','return !!a&&!!b&&a.axis===b.axis&&a.owner===b.owner');
app=change(app,'surfaceEdgesToggle.onclick = () => {',`axisToggle.onclick = () => {
 if(axisToggle.disabled)return;
 if(axisOn){axisOn=false;updateControls();scheduleDraw();return;}
 const owner=model;if(!owner||owner.source.edition!=="IFC4X3_ADD2")return;
 const source=owner.source,edit=editIdentity;
 void operate("previewing",async control=>{
  try{
   const snapshot=source.history?await source.history.readSnapshot(editControl(control)):source.snapshot;
   const result=await inspectAxisLines(snapshot,control);control.signal.throwIfAborted();
   if(model!==owner||owner.source!==source||editIdentity!==edit||owner.typePreview||activeSection(owner)||!placedPreview(owner)?.meshes.length)throw Error("axis.stale");
   if(result.unsupported.length)throw Error("axis.unsupported");
   if(result.lines.length>256)throw Error("axis.limit");
   if(!result.lines.length)throw Error("axis.empty");
   axisCache={owner,source,edit,lines:result.lines};axisOn=true;updateControls();scheduleDraw();
  }catch(error){if(control.signal.aborted)throw error;if(error instanceof Error&&["axis.stale","axis.unsupported","axis.limit","axis.empty"].includes(error.message))throw error;throw Error("axis.failed");}
 });
};
surfaceEdgesToggle.onclick = () => {`);
app=change(app,'    if (measuring && view === (model?.typePreview?.view ?? placedPreview(model))) drawMeasurement(context, settings, projection.project, measured);',
`    if(input.axis){context.save();try{context.strokeStyle="#df2e97";context.lineWidth=2*pixelRatio;context.setLineDash([6*pixelRatio,4*pixelRatio]);for(const line of input.axis.lines){const id=String(line.productId);if(current.visibility?.hidden.has(id)||current.isolation&&current.isolation.id!==id)continue;const a=projection.project(line.points[0]),b=projection.project(line.points[1]);if(![...a,...b].every(Number.isFinite))continue;context.beginPath();context.moveTo(a[0],a[1]);context.lineTo(b[0],b[1]);context.stroke();}}finally{context.restore();}}
    if (measuring && view === (model?.typePreview?.view ?? placedPreview(model))) drawMeasurement(context, settings, projection.project, measured);`);
app=change(app,'else setStatus("error", failure instanceof Error ? failure.message : String(failure));',`else if(failure instanceof Error&&failure.message==="axis.unsupported")setStatus("axisUnsupported");
      else if(failure instanceof Error&&failure.message==="axis.empty")setStatus("axisEmpty");
      else if(failure instanceof Error&&failure.message==="axis.limit")setStatus("axisLimit");
      else if(failure instanceof Error&&failure.message==="axis.stale")setStatus("axisStale");
      else if(failure instanceof Error&&failure.message==="axis.failed")setStatus("axisFailed");
      else setStatus("error", failure instanceof Error ? failure.message : String(failure));`);
const moduleSource=readFileSync(file,"utf8");
const marker='type Point=[number,number,number];';assert.ok(moduleSource.includes(marker));
const axisSource=`import {IfcGeometryGraph,ifcAggregate,ifcMultiply,ifcTransform} from "../🚪️io/geometry.ts";
import {captureIfcIoControlScope,ifcCheckpoint,runIfcIoSteps} from "../🚪️io/control.ts";
import {ifcGeometryVectorSteps} from "../🚪️io/geometry/vector.ts";
import {ifcIsSubtype} from "../🧬️schema/📚️catalog/🟦️.ts";
`+moduleSource.slice(moduleSource.indexOf(marker));
if(process.env.AXIS_STRICT==="1"){
 const ts=await import("typescript"),config=ts.readConfigFile(resolve("tsconfig.json"),ts.sys.readFile),parsed=ts.parseJsonConfigFileContent(config.config,ts.sys,process.cwd());
 const options={...parsed.options,noEmit:true,erasableSyntaxOnly:false},host=ts.createCompilerHost(options),read=host.readFile.bind(host),exists=host.fileExists.bind(host),get=host.getSourceFile.bind(host);
 host.fileExists=(name)=>resolve(name)===virtual||exists(name);
 host.readFile=(name)=>resolve(name)===virtual?axisSource:resolve(name)===appPath?app:read(name);
 host.getSourceFile=(name,lang,onError,create)=>resolve(name)===virtual?ts.createSourceFile(name,axisSource,lang):resolve(name)===appPath?ts.createSourceFile(name,app,lang):get(name,lang,onError,create);
 const program=ts.createProgram([appPath],options,host),diagnostics=ts.getPreEmitDiagnostics(program);for(const d of diagnostics){const where=d.file&&d.start!==undefined?d.file.fileName+":"+d.file.getLineAndCharacterOfPosition(d.start).line+": ":"";console.log(where+ts.flattenDiagnosticMessageText(d.messageText," "))}console.log(JSON.stringify({diagnostics:diagnostics.length}));process.exit(diagnostics.length?1:0);
}
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"axis-viewport",setup(builder){
 builder.onResolve({filter:/axis-preview[.]ts$/},()=>({path:virtual}));
 builder.onLoad({filter:/[.]ts$/},({path})=>path===virtual?{contents:axisSource,loader:"ts",resolveDir:prototype}:path===appPath?{contents:app,loader:"ts",resolveDir:prototype}:undefined);
}}]});
const original=readFileSync(buildPath,"utf8"),anchor='  readFile(join(root, "index.html"), "utf8"),\n  readFile(join(root, "app.ts"), "utf8"),';
const buildSource=change(original,anchor,`  Promise.resolve(${JSON.stringify(html)}),\n  Promise.resolve(${JSON.stringify(app)}),`);
Bun.plugin({name:"axis-build-markup",setup(builder){builder.onLoad({filter:/build[.]ts$/},({path})=>path===buildPath?{contents:buildSource,loader:"ts",resolveDir:prototype}:undefined)}});
console.log(JSON.stringify({appBefore:sha(readFileSync(appPath,"utf8")),appAfter:sha(app),htmlBefore:sha(readFileSync(htmlPath,"utf8")),htmlAfter:sha(html),axis:sha(axisSource)}));
try{await import(pathToFileURL(buildPath).href)}finally{Bun.build=build}
