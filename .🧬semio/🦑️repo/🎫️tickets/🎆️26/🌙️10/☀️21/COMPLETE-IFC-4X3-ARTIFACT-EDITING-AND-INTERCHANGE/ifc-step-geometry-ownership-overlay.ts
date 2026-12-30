/** 🛂 Keeps a new STEP parse private through mesh admission. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
export const app=join(root,"🧪️prototype","app.ts");
export const geometry=join(root,"🚪️io","geometry.ts");
const once=(source:string,anchor:string,result:string)=>{
  assert.equal(source.split(anchor).length,2,anchor.slice(0,200));
  return source.replace(anchor,()=>result);
};

export function geometrySource(source:string):string {
  const first='import {IfcStepError, ifcNumber, ifcCheckpoint, type IfcIoControl} from "./step.ts";';
  source=once(source,first,`import {IfcStepError, ifcNumber, ifcCheckpoint, parseIfc4x3Step, type IfcIoControl} from "./step.ts";
import {IfcEditError,runIfcEditAsync,validateIfcNativeShapeSteps,type IfcApplyOptions} from "../🧬️schema/🔺️diff/🟦️.ts";`);
  source=once(source,"type IfcIoSteps} from \"./control.ts\";","type IfcIoSteps,type IfcIoControlScope} from \"./control.ts\";");
  source=once(source,`    const graph=new IfcGeometryGraph(admitted.artifact),batch=control.batchSize!,total=graph.snapshot.entities.length;`,`    return {artifact:await IfcGeometryGraph.#indexOwned(admitted.artifact,control),fidelity:"lossless",diagnostics:[]};
  }
  /** 📥 Reads native STEP and completes all mesh work before publishing its privately parsed graph. */
  static async readStep(source:string, input:IfcGeometryControl={}):Promise<{snapshot:IfcSnapshot;geometry:IfcExchangeOutcome<IfcTriangleMesh[]>}> {
    if(typeof source!=="string")throw new IfcStepError("step.input","Native STEP text is required");
    const captured=captureIfcGeometryControl(input);
    const scope=captureIfcIoControlScope(captured);
    const control=scope.control;
    return scope.run(async()=>{
      const snapshot=await parseIfc4x3Step(source,control);
      await ifcCheckpoint(control,"native-shape",0,snapshot.entities.length);
      const options:IfcApplyOptions={signal:control.signal,maxEntities:control.maxEntities,maxValues:control.maxValues,maxDepth:control.maxDepth,yieldEvery:control.batchSize,
        onProgress:progress=>control.progress?.({...progress,phase:"native-shape"})};
      try {
        await runIfcEditAsync(validateIfcNativeShapeSteps(snapshot,"snapshot",options),options);
      } catch(error) {
        scope.rethrowCallerFailure();
        if(!(error instanceof IfcEditError))throw error;
        if(error.code==="cancelled")throw new IfcStepError("io.cancelled",error.message);
        return {snapshot,geometry:{fidelity:"unsupported",diagnostics:[{code:"exchange.graph",severity:"error",message:error.message,entityIds:[]}]}};
      }
      const graph=await IfcGeometryGraph.#indexOwned(snapshot,control);
      return {snapshot,geometry:await extractIfcGraphTriangles(graph,captured,scope)};
    });
  }
  static async #indexOwned(snapshot:IfcSnapshot,control:IfcIoControl):Promise<IfcGeometryGraph> {
    const graph=new IfcGeometryGraph(snapshot),batch=control.batchSize!,total=snapshot.entities.length;`);
  source=once(source,`    return{artifact:graph,fidelity:'lossless',diagnostics:[]};`,`    return graph;`);
  const binding=`  const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};const graph=admitted.artifact;snapshot=graph.snapshot;`;
  return once(source,binding,`  const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));
  if(!admitted.artifact)return {fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};
  return scope.run(()=>extractIfcGraphTriangles(admitted.artifact!,captured,scope));
}

/** 📐 Projects privately parsed STEP and retains the native snapshot with exactly one graph admission. */
export const readIfc4x3StepGeometry=IfcGeometryGraph.readStep;

async function extractIfcGraphTriangles(graph:IfcGeometryGraph,captured:ReturnType<typeof captureIfcGeometryControl>,scope:IfcIoControlScope):Promise<IfcExchangeOutcome<IfcTriangleMesh[]>> {
  const control=scope.control,snapshot=graph.snapshot;`);
}

export function appSource(source:string):string {
  source=once(source,`import { extractIfc4x3Triangles, type IfcExchangeDiagnostic, type IfcTriangleMesh }`,`import { extractIfc4x3Triangles, readIfc4x3StepGeometry, type IfcExchangeDiagnostic, type IfcTriangleMesh }`);
  source=once(source,`  const geometry = await extractIfc4x3Triangles(snapshot, geometryControl);
  const meshes = geometry.artifact ?? [];`,`  return finishPlacedPreview(snapshot,await extractIfc4x3Triangles(snapshot,geometryControl),textured,control);
}

async function finishPlacedPreview(snapshot:IfcSnapshot,geometry:Awaited<ReturnType<typeof extractIfc4x3Triangles>>,textured:boolean,control:OperationControl) {
  const meshes = geometry.artifact ?? [];`);
  source=once(source,`    const initial = await parseIfc4x3Step(text, control);
    const history = draft ? await replayIfcDraft(initial, draft.commands, control) : undefined;
    const snapshot = history ? await history.readSnapshot(editControl(control)) : initial;`,`    let projecting=false;
    const prepared=draft?undefined:await readIfc4x3StepGeometry(text,{
      ...control,progress:event=>{
        if(!projecting&&event.phase==="native-shape"){projecting=true;setStatus("preview");}
        control.progress?.(projecting?{...event,phase:"prototype-geometry"}:event);
      },
    });
    const initial=prepared?.snapshot??await parseIfc4x3Step(text,control);
    const history=draft?await replayIfcDraft(initial,draft.commands,control):undefined;
    const snapshot=history?await history.readSnapshot(editControl(control)):initial;`);
  return once(source,`    const { view: placed, products } = await preparePlacedPreview(snapshot, hasTextureMaps, previewControl);`,`    const {view:placed,products}=prepared
      ? await finishPlacedPreview(snapshot,prepared.geometry,hasTextureMaps,previewControl)
      : await preparePlacedPreview(snapshot,hasTextureMaps,previewControl);`);
}

export function ownershipUpdates():Map<string,string> {
  return new Map([[geometry,geometrySource(readFileSync(geometry,"utf8"))],[app,appSource(readFileSync(app,"utf8"))]]);
}
