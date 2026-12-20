/** 🌱️ How code reads an authored value whose schema moved since the value was written (or the other way round): the property a value lacks is filled from the `default` its schema declares, a property the schema does not know is dropped where the object is closed (`additionalProperties: false`), and a property of the root that is required without a default is waived (reported, never invented). A fleet runs every machine on its own snapshot of the code while the values replicate live, so a strict read would brick every importer of the value (`/floor is required`) until all machines agree; a tolerant read keeps the old code working on a newer value and the new code on an older one. Pure and language-agnostic.
 * @see ./🧪️tests/🟦️.ts, ./🧪️tests/🐍️oracle.py the independent oracle, ./🧪️tests/🔣️.json the vectors */
export type SchemaEvolutionV1=Readonly<{value:unknown;schema:Readonly<Record<string,unknown>>;filled:readonly string[];dropped:readonly string[];waived:readonly string[]}>;

type Node=Readonly<Record<string,unknown>>;
const record=(value:unknown):value is Node=>value!==null&&typeof value==="object"&&!Array.isArray(value);
const clone=<T>(value:T):T=>JSON.parse(JSON.stringify(value)) as T;

/** 🔗️ Resolves a local `$ref` (`#/a/b`) against the document; anything else resolves to the node itself. */
function resolve(document:Node,node:Node):Node{
 let current=node;
 for(let hops=0;hops<32&&typeof current.$ref==="string"&&current.$ref.startsWith("#/");hops++){
  let target:unknown=document;
  for(const part of current.$ref.slice(2).split("/"))target=record(target)?target[part.replaceAll("~1","/").replaceAll("~0","~")]:undefined;
  if(!record(target))return current;
  current=target;
 }
 return current;
}

/** 🌱️ Evolves `value` to the schema: defaults filled, unknown properties of closed objects dropped (both recursively through `properties`, `items` and local `$ref`), required root properties without a default waived. The returned `schema` is the document with the waived names removed from the root `required` (a copy), so the caller validates the evolved value against it with its own validator. */
export function evolveToSchemaV1(document:Node,value:unknown):SchemaEvolutionV1{
 const filled:string[]=[],dropped:string[]=[],waived:string[]=[];
 const walk=(schemaNode:Node,input:unknown,path:string,root:boolean):unknown=>{
  const node=resolve(document,schemaNode);
  if(Array.isArray(input)&&record(node.items))return input.map((item,index)=>walk(node.items as Node,item,`${path}/${index}`,false));
  if(!record(input)||!record(node.properties))return input;
  const properties=node.properties as Node,out:Record<string,unknown>={};
  for(const [key,item] of Object.entries(input)){
   if(!(key in properties)){if(node.additionalProperties===false){dropped.push(`${path}/${key}`);continue;}out[key]=item;continue;}
   out[key]=walk(properties[key] as Node,item,`${path}/${key}`,false);
  }
  for(const [key,child] of Object.entries(properties)){
   if(key in out)continue;
   const resolved=resolve(document,child as Node);
   if("default" in resolved){out[key]=clone(resolved.default);filled.push(`${path}/${key}`);}
   else if(root&&Array.isArray(node.required)&&node.required.includes(key))waived.push(`${path}/${key}`);
  }
  return out;
 };
 const result=walk(document,value,"",true);
 const schema=clone(document) as Record<string,unknown>;
 if(waived.length>0&&Array.isArray(schema.required)){const names=new Set(waived.map(path=>path.slice(1)));schema.required=(schema.required as string[]).filter(name=>!names.has(name));}
 return Object.freeze({value:result,schema,filled:Object.freeze(filled),dropped:Object.freeze(dropped),waived:Object.freeze(waived)});
}
