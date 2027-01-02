/** 📋️ Root selections derived from already-admitted duplicate identities. */
export function duplicateSelection(mutations:readonly {readonly mutation:string;readonly layerId:string;readonly identities?:readonly {readonly source:string;readonly target:string}[]}[],ids:readonly string[]):string[] {
  const copies=new Map<string,string>();
  for(const mutation of mutations){
    if(mutation.mutation==="replaceTextPath")continue;
    const root=mutation.mutation==="duplicateLayer"?mutation.identities?.find(identity=>identity.source===mutation.layerId):undefined;
    if(!root)throw new Error("drawing.internal.invariant");
    copies.set(mutation.layerId,root.target);
  }
  return ids.flatMap(id=>{const target=copies.get(id);if(target===undefined)return [];copies.delete(id);return [target];});
}

type SourceNode={readonly id:string;readonly kind:string;readonly children?:readonly SourceNode[];readonly path?:{readonly layerId:string;readonly startOffset:number;readonly side:string}};
type Copy={readonly layerId:string;readonly identities:readonly {readonly source:string;readonly target:string}[]};
/** 🧵️ Rebinds copied text to a separately copied guide after all roots exist. */
export function duplicateTextPathRepairs(roots:readonly SourceNode[],copies:readonly Copy[]):{mutation:"replaceTextPath";layerId:string;path:{layerId:string;startOffset:number;side:string}}[] {
 const ids=new Map<string,{target:string;owner:number;kind:string}>(),texts:{node:SourceNode;owner:number}[]=[];
 roots.forEach((root,owner)=>{const copy=copies[owner];if(!copy||copy.layerId!==root.id)throw Error("drawing.internal.invariant");const assigned=new Map(copy.identities.map(id=>[id.source,id.target]));
  const visit=(node:SourceNode)=>{const target=assigned.get(node.id);if(!target||ids.has(node.id))throw Error("drawing.internal.invariant");ids.set(node.id,{target,owner,kind:node.kind});if(node.kind==="text"&&node.path)texts.push({node,owner});if(node.kind==="group")node.children?.forEach(visit);};visit(root);
 });
 return texts.flatMap(({node,owner})=>{const path=node.path!,guide=ids.get(path.layerId),text=ids.get(node.id)!;if(!guide||guide.owner===owner||!(guide.kind==="path"||guide.kind==="shape"))return [];return [{mutation:"replaceTextPath" as const,layerId:text.target,path:{...path,layerId:guide.target}}];});
}


type BooleanSourceNode={readonly id:string;readonly kind:string;readonly children?:readonly (BooleanSourceNode|string)[]};
/** 🔀️ Plans replayable operand repairs after every selected root has been copied. */
export function duplicateBooleanOperandRepairs(roots:readonly BooleanSourceNode[],copies:readonly Copy[]):{mutation:"replaceBooleanOperands";layerId:string;operands:string[]}[] {
 const ids=new Map<string,{target:string;owner:number}>(),booleans:{node:BooleanSourceNode;owner:number}[]=[];
 roots.forEach((root,owner)=>{const copy=copies[owner];if(!copy||copy.layerId!==root.id)throw Error("drawing.internal.invariant");const assigned=new Map(copy.identities.map(id=>[id.source,id.target]));
  const visit=(node:BooleanSourceNode)=>{const target=assigned.get(node.id);if(!target||ids.has(node.id))throw Error("drawing.internal.invariant");ids.set(node.id,{target,owner});if(node.kind==="boolean")booleans.push({node,owner});if(node.kind==="group")node.children?.forEach(child=>{if(typeof child!=="string")visit(child);});};visit(root);
 });
 return booleans.flatMap(({node,owner})=>{let changed=false;const operands=(node.children??[]).map(child=>{if(typeof child!=="string")throw Error("drawing.internal.invariant");const copy=ids.get(child);if(copy&&copy.owner!==owner)changed=true;return copy?.target??child;});return changed?[{mutation:"replaceBooleanOperands" as const,layerId:ids.get(node.id)!.target,operands}]:[];});
}
