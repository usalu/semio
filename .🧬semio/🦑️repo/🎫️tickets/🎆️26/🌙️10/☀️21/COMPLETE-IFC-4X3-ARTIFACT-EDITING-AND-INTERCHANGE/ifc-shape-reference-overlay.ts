/** 🧭 Retains only the parsed syntax of repeated schema references. */
import assert from "node:assert/strict";
export {sourceFile,preimage} from "./ifc-shape-leaf-overlay.ts";
export function shapeReference(source:string):string {
  const declaration='interface Job {value:unknown;schema:Shape;document:Shape;depth:number}';
  const loop='  while(schema.$ref){const[uri,pointer]=schema.$ref.split("#");if(uri){const target=sources.get(uri);if(!target)refuse("native shape references an unknown schema");document=target!;}if(document===documents.snapshot&&["/$defs/EntityId","/$defs/Unsigned64","/$defs/Signed64"].includes(pointer??"")){nativeInteger=pointer!.split("/").at(-1);break;}schema=(pointer?pointer.slice(1).split("/").reduce<unknown>((item,key)=>(item as Record<string,unknown>)[key]!,document):document)as Shape;}';
  assert.equal(source.split(declaration).length,2);
  assert.equal(source.split(loop).length,2);
  return source.replace(declaration,declaration+'\ntype ReferencePath = {uri:string;keys:string[];nativeInteger?:string};')
    .replace(' const stack:Iterator<Job>[]=', ' const references=new Map<string,ReferencePath>();\n const stack:Iterator<Job>[]=')
    .replace(loop,[
      '  while(schema.$ref){',
      '   const reference=schema.$ref;',
      '   let path=references.get(reference);',
      '   if(!path){',
      '    const [uri,pointer]=reference.split("#");',
      '    const keys=pointer?pointer.slice(1).split("/"):[];',
      '    const nativeInteger=pointer==="/$defs/EntityId"?"EntityId":pointer==="/$defs/Unsigned64"?"Unsigned64":pointer==="/$defs/Signed64"?"Signed64":undefined;',
      '    path={uri:uri!,keys,nativeInteger};',
      '    if(references.size<128)references.set(reference,path);',
      '   }',
      '   if(path.uri){const target=sources.get(path.uri);if(!target)refuse("native shape references an unknown schema");document=target!;}',
      '   if(document===documents.snapshot&&path.nativeInteger){nativeInteger=path.nativeInteger;break;}',
      '   schema=document;',
      '   for(const key of path.keys)schema=(schema as Record<string,unknown>)[key] as Shape;',
      '  }',
    ].join('\n'));
}
