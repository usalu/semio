/** 🧷 Guarded local explanations for space profiles that cannot be previewed. */
import {createHash} from 'node:crypto';
const hash=(source:string)=>createHash('sha256').update(source).digest('hex');
function replace(source:string,before:string,after:string){if(source.split(before).length!==2)throw Error('Open-space source anchor changed');return source.replace(before,after)}
export function openSpaceGeometry(source:string){
 if(hash(source)!=='e48b611caac16c7d75939b35837afcefbb228dbf10836943b81fe5236e10a622')throw Error('Open-space geometry preimage changed');
 return replace(source,'      diagnostics.push({code:"geometry.unsupported-product",severity:"error",message:String(error),entityIds:[product.id]});',`      if(product.name==='IFCSPACE'&&error instanceof IfcStepError&&error.code==='geometry.profile-closure')diagnostics.push({code:'geometry.open-space-profile',severity:'warning',message:'An open space profile polyline prevents this geometry from being previewed.',entityIds:[product.id]});
      diagnostics.push({code:"geometry.unsupported-product",severity:"error",message:String(error),entityIds:[product.id]});`);
}
export function openSpaceApp(source:string){
 if(hash(source)!=='facf02148e400fe635976210fb2386554943b547a63d3f8515c4851cc5583664')throw Error('Open-space app preimage changed');
 source=replace(source,'findingAdvancedSelf: "A B-spline boundary is declared self-intersecting; its shape has not been validated.",','findingOpenSpace: "An open space profile polyline prevents this geometry from being previewed.", findingAdvancedSelf: "A B-spline boundary is declared self-intersecting; its shape has not been validated.",');
 source=replace(source,'findingAdvancedSelf: "Eine B-Spline-Begrenzung ist als selbstschneidend angegeben; ihre Form wurde nicht geprüft.",','findingOpenSpace: "Eine offene Polylinie des Raumprofils verhindert die Vorschau dieser Geometrie.", findingAdvancedSelf: "Eine B-Spline-Begrenzung ist als selbstschneidend angegeben; ihre Form wurde nicht geprüft.",');
 source=replace(source,'finding.code === "geometry.advanced-2d-control-boundary" ? locale : "en"','finding.code === "geometry.advanced-2d-control-boundary" || finding.code === "geometry.open-space-profile" ? locale : "en"');
 return replace(source,'finding.code === "geometry.advanced-2d-control-boundary" ? text.findingAdvanced2d : finding.message','finding.code === "geometry.advanced-2d-control-boundary" ? text.findingAdvanced2d : finding.code === "geometry.open-space-profile" ? text.findingOpenSpace : finding.message');
}
