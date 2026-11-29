/** 🛂️ Admits the authored execution service of every target of every generated command family: its declaration validates under the closed execution schema and names the kind the plugin derives from the target; the families that hold no target and the targets that are refused come back as rows (`family:name`), never thrown, so a caller asserts exactly what is refused. */
export type ExecutionTargetV1=Readonly<{metadata?:Readonly<{semio?:Readonly<{execution?:unknown}>}>}>;

/** 🧮️ What the admission found: how many targets passed, which families are empty and which targets were refused. */
export type ExecutionAdmissionV1=Readonly<{admitted:number;empty:readonly string[];refused:readonly string[]}>;

/** 🛂️ Admits every target of every family through `validate` (the closed schema of the execution declaration) and `kindOf` (the kind the plugin derives, which may throw for a declaration it refuses).
 * @see ../🧬️schema/🔣️.json */
export function targetExecutionAdmissionV1(groups:Readonly<Record<string,Readonly<Record<string,ExecutionTargetV1>>>>,validate:(declaration:unknown)=>boolean,kindOf:(target:ExecutionTargetV1)=>string|undefined):ExecutionAdmissionV1{
 const empty:string[]=[],refused:string[]=[];
 let admitted=0;
 for(const [family,targets] of Object.entries(groups)){
  if(Object.keys(targets).length===0)empty.push(family);
  for(const [name,target] of Object.entries(targets)){
   const declaration=target.metadata?.semio?.execution as {kind?:string}|undefined;
   let kind:string|undefined;
   try{kind=kindOf(target);}catch{kind=undefined;}
   if(declaration!==undefined&&validate(declaration)&&kind===declaration.kind)admitted++;else refused.push(`${family}:${name}`);
  }
 }
 return Object.freeze({admitted,empty,refused});
}
