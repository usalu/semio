/** 🧵 Ticket-only same-open worker handoff for an earlier composite proof. */
import {createHash} from 'node:crypto';
function replace(source:string,a:string,b:string){if(source.split(a).length!==2)throw Error('Composite worker anchor changed');return source.replace(a,b)}
export function compositeWorker(source:string){
 if(createHash('sha256').update(source).digest('hex')!=='6d9bb8c9c7cee31bae2a6cc628b09dbe193e8eb0f58912f75f666f9bffcc4625')throw Error('Composite worker preimage changed');
 return compositeWorkerAnchors(source);
}
export function compositeWorkerAnchors(source:string){
 source=replace(source,'import type { GeometryGraph } from "../../../../../📐️geometry/📖️graph/🟦️.ts";','import type { GeometryGraph } from "../../../../../📐️geometry/📖️graph/🟦️.ts";\nimport {openOwnedCardinalEvidence} from "./ifc-earlier-composite-open.ts";\nimport {projectControlled as projectSourceOwned} from "../../../../../📐️geometry/🟦️.ts";');
 source=replace(source,'  let scene: GeometryScene | undefined;\n  let metresPerUnit: number | undefined;',`  const openComposite=async(edition:"IFC4"|"IFC2X3")=>{
    if(!request.preview||source.length>1_000_000||!/IFCCOMPOSITECURVE/i.test(source)||!/IFCARBITRARYPROFILEDEFWITHVOIDS/i.test(source))return;
    return await openOwnedCardinalEvidence(source,edition,undefined,{yieldNow:()=>hostContinuations.yieldContinuation(),progress:event=>progress(event.phase,event.completed,event.total),decodeProgress:(work,budget)=>progress("edition-parse",work,budget)});
  };
  let scene: GeometryScene | undefined;
  let metresPerUnit: number | undefined;`);
 source=replace(source,'    const {owner,model} = Ifc4NameOwner.openSource(source, options);',`    const composite=await openComposite("IFC4"),ordinary=composite?undefined:Ifc4NameOwner.openSource(source, options);
    const owner=(composite?.owner??ordinary!.owner) as Ifc4NameOwner,model=(composite?.model??ordinary!.model) as ReturnType<typeof Ifc4NameOwner.openSource>["model"];`);
 source=replace(source,'      scene = projectIfc4(model, undefined, projectProgress);','      scene = composite?projectSourceOwned(composite.graph as Ifc4GeometryGraph,undefined,projectProgress,composite.capability):projectIfc4(model, undefined, projectProgress);');
 source=replace(source,'    const model = decodeIfc2x3(source, options);','    const composite=await openComposite("IFC2X3"),model=(composite?.model??decodeIfc2x3(source,options)) as ReturnType<typeof decodeIfc2x3>;');
 source=replace(source,'    const owner = new Ifc2x3NameOwner(model);','    const owner=(composite?.owner??new Ifc2x3NameOwner(model)) as Ifc2x3NameOwner;');
 source=replace(source,'      scene = projectIfc2x3(model, undefined, projectProgress);','      scene = composite?projectSourceOwned(composite.graph as Ifc2x3GeometryGraph,undefined,projectProgress,composite.capability):projectIfc2x3(model, undefined, projectProgress);');
 return source;
}
