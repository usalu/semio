/**
 * 🗜️ Builds the compact runtime form of a JSON schema: the definitions a Rust core reads plus every definition they reach through `#/definitions/Name` references.
 * Native crates embed the subset instead of the full schema so they stay inside the source gate; a test next to each generator proves the subset equals its full source.
 * @see https://json-schema.org/understanding-json-schema/structuring#ref
 */
export type SchemaDocumentV1=Readonly<{definitions:Readonly<Record<string,unknown>>}>;

const REFERENCE_V1=/^#\/definitions\/([^/]+)/;

/** 🔗️ Adds the name of every definition `node` references, at any depth, to `into`. */
export const referencedDefinitionsV1=(node:unknown,into:Set<string>=new Set()):Set<string>=>{
 if(Array.isArray(node)) for(const item of node) referencedDefinitionsV1(item,into);
 else if(node!==null&&typeof node==="object") for(const [key,value] of Object.entries(node)){
  const name=key==="$ref"&&typeof value==="string"?REFERENCE_V1.exec(value)?.[1]:undefined;
  if(name!==undefined) into.add(name);
  else referencedDefinitionsV1(value,into);
 }
 return into;
};

/** 🗜️ The roots and everything they reference, sorted by name; refuses a root or reference the schema does not define. */
export const definitionClosureV1=(schema:SchemaDocumentV1,roots:readonly string[]):Record<string,unknown>=>{
 const names=new Set<string>(),todo=[...roots];
 for(let name=todo.pop();name!==undefined;name=todo.pop()){
  if(names.has(name)) continue;
  if(!(name in schema.definitions)) throw new Error(`Schema definition ${name} is not defined`);
  names.add(name);
  todo.push(...referencedDefinitionsV1(schema.definitions[name]));
 }
 return Object.fromEntries([...names].sort().map(name=>[name,schema.definitions[name]]));
};

/** 📝️ The checked-in text of a subset. */
export const runtimeSubsetTextV1=(subset:unknown):string=>`${JSON.stringify(subset)}\n`;
