/** 🎯 Adds a bounded occurrence dispatch while retaining the full graph and opening index. */
import assert from "node:assert/strict";
export function selectedGeometry(source:string):string {
 const signature="export function projectControlled<V>(graph: GeometryGraph<V>, limits: GeometryLimits = DEFAULT_GEOMETRY_LIMITS, progress: (value: GeometryProgress) => GeometryControl = () => \"continue\", claimComposite?:(graph:object)=>CompositeClaims|undefined): GeometryScene {";
 const end="export function project<V>(graph: GeometryGraph<V>): GeometryScene";
 assert.equal(source.split(signature).length,2);assert.equal(source.split(end).length,2);
 let selected=source;
 selected=selected.replace(signature,signature.replace("export function projectControlled<V>(graph:","function projectGraph<V>(selected:bigint|undefined, graph:"));
 const check="  const {projector,ref,productHint}=createProjector";
 assert.equal(selected.split(check).length,2);
 selected=selected.replace(check,"  if(selected!==undefined&&(typeof selected!==\"bigint\"||selected<=0n||selected>18446744073709551615n||Object.keys(limits).length!==4||([\"work\",\"vertices\",\"triangles\",\"depth\"] as const).some(key=>!Number.isSafeInteger(limits[key])||limits[key]<0||limits[key]>DEFAULT_GEOMETRY_LIMITS[key]))) return {meshes: [], issues: [{entity: 0n, reason: \"invalid-selected-geometry-request\"}], status: \"limited\", work: 0};\n"+check);
 const loop="    for (const product of projector.entities.values()) {";
 assert.equal(selected.split(loop).length,2);
 selected=selected.replace(loop,"    const selectedProduct=selected===undefined?undefined:projector.entities.get(selected);\n    if(selected!==undefined&&(!selectedProduct||!productHint(selectedProduct)||ref(selectedProduct,6)===undefined)){projector.scene.issues.push({entity:selected,reason:\"selected-product-has-no-representation\"});return projector.scene;}\n    for (const product of selectedProduct?[selectedProduct]:projector.entities.values()) {");
 return selected.replace(end,`export function projectControlled<V>(graph: GeometryGraph<V>, limits: GeometryLimits = DEFAULT_GEOMETRY_LIMITS, progress: (value: GeometryProgress) => GeometryControl = () => "continue", claimComposite?:(graph:object)=>CompositeClaims|undefined): GeometryScene {return projectGraph(undefined,graph,limits,progress,claimComposite);}
export function projectSelected<V>(selected: bigint, graph: GeometryGraph<V>, limits: GeometryLimits = DEFAULT_GEOMETRY_LIMITS, progress: (value: GeometryProgress) => GeometryControl = () => "continue", claimComposite?:(graph:object)=>CompositeClaims|undefined): GeometryScene {if(typeof selected!=="bigint")return {meshes:[],issues:[{entity:0n,reason:"invalid-selected-geometry-request"}],status:"limited",work:0};return projectGraph(selected,graph,limits,progress,claimComposite);}
`+end);
}
