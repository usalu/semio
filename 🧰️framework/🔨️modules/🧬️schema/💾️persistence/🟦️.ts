/** 💾️ Persisted records: one schema declaration of a record kept on disk as files beside each other, from which its writer and its reader are generated, so a save and a load can never disagree about the layout, the order, the format identity or the shape of a part.
 * @see ./🧬️schema/🔣️.json
 * @see ./🏭️generate/🟦️.ts */
import {createHash} from "node:crypto";
import {compileJsonSchemaSubset} from "../✅️validator/🟦️.ts";
import declarationSchema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧾️ The declaration of a persisted record (`Declaration` of `./🧬️schema/🔣️.json`). */
export type PersistedRecordDeclarationV1=Readonly<{id:string;title:Readonly<{en:string;de:string}>;folder:string;key:string;index:string;format:Readonly<{part:string;field:string;version:number;fingerprint:string}>;parts:readonly PersistedRecordPartV1[]}>;
/** 🧩️ One file of a record (`Part` of `./🧬️schema/🔣️.json`). */
export type PersistedRecordPartV1=Readonly<{name:string;suffix:string;definition:string;presence:"required"|"optional";versioned:boolean}>;
/** 🔌️ What a generated codec needs from its owner: whole-file reads (`undefined` for a file that is missing or unreadable), atomic whole-file writes, removal of a file that may be missing, and the validation of a value against one definition of the owner's schema. */
export type PersistedRecordPortsV1=Readonly<{read:(path:string)=>unknown;write:(path:string,value:unknown)=>void;remove:(path:string)=>void;valid:(definition:string,value:unknown)=>boolean}>;
/** 📖️ What a generated reader answers for one key: the parts of a record of the current format, or the index value of any other record (another or no format identity, an invalid or unreadable part) with the format it declares. */
export type PersistedRecordReadV1<Parts>=Readonly<{kind:"current";key:string;parts:Parts}>|Readonly<{kind:"foreign";key:string;value:unknown;format:number|undefined}>;
/** 📚️ A JSON schema document with `definitions`, as the generator reads it. */
export type PersistedRecordSchemaV1=Readonly<{definitions:Readonly<Record<string,unknown>>}>;
type MessageKeyV1=keyof typeof declarationSchema.definitions.Messages.const.en;

const declarationValidator=compileJsonSchemaSubset({...declarationSchema,$ref:"#/definitions/Declaration"});

/** 🗣️ The bilingual error of a persisted record: `reason` names the message, `texts` carries it in English and German, `message` holds both. */
export function persistedRecordErrorV1(reason:MessageKeyV1,values:Readonly<Record<string,string|number>>):Error&Readonly<{reason:MessageKeyV1;texts:Readonly<{en:string;de:string}>}>{
 const fill=(text:string)=>text.replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(values[name]??`{${name}}`)),messages=declarationSchema.definitions.Messages.const,texts=Object.freeze({en:fill(messages.en[reason]),de:fill(messages.de[reason])});
 return Object.assign(new Error(`${texts.en}\nDeutsch: ${texts.de}`),{reason,texts});
}

/** 🚫️ The refusal a generated writer throws for a part that does not match its definition. */
export const persistedRecordRefusalV1=(record:string,key:string,part:string,definition:string)=>persistedRecordErrorV1("refused",{record,key,part,definition});
/** 🔑️ The refusal a generated codec throws for a key that does not match the declared key pattern. */
export const persistedRecordKeyRefusalV1=(record:string,key:string,pattern:string)=>persistedRecordErrorV1("key",{record,key,pattern});

/** 🛂️ Reads the declaration `definition` of `schema` (a `const` holding a `Declaration`) and requires it to be valid and consistent with the schema it lives in. */
export function requirePersistedRecordDeclarationV1(schema:PersistedRecordSchemaV1,definition:string):PersistedRecordDeclarationV1{
 const value=(schema.definitions[definition] as {const?:unknown}|undefined)?.const,errors=declarationValidator.validate(value);
 if(errors.length)throw persistedRecordErrorV1("declaration",{definition,detail:errors[0]!});
 const declaration=value as PersistedRecordDeclarationV1,names=declaration.parts.map(part=>part.name),suffixes=declaration.parts.map(part=>part.suffix);
 const inconsistent=(detail:string)=>persistedRecordErrorV1("layout",{definition,detail});
 if(new Set(names).size!==names.length)throw inconsistent("part names repeat");
 if(new Set(suffixes).size!==suffixes.length)throw inconsistent("part suffixes repeat");
 const index=declaration.parts.findIndex(part=>part.name===declaration.index),format=declaration.parts.findIndex(part=>part.name===declaration.format.part);
 if(index<0||declaration.parts[index]!.presence!=="required"||!declaration.parts[index]!.versioned)throw inconsistent(`index ${declaration.index} is not a required versioned part`);
 if(format<0||declaration.parts[format]!.presence!=="required"||!declaration.parts[format]!.versioned)throw inconsistent(`format part ${declaration.format.part} is not a required versioned part`);
 if(format>index)throw inconsistent(`format part ${declaration.format.part} must be written before the index ${declaration.index}`);
 for(const part of declaration.parts)if(!Object.hasOwn(schema.definitions,part.definition))throw inconsistent(`part ${part.name} names the missing definition ${part.definition}`);
 const field=(schema.definitions[declaration.parts[format]!.definition] as {properties?:Record<string,{type?:unknown}>;required?:string[]}|undefined);
 if(field?.properties?.[declaration.format.field]?.type!=="integer"||!field.required?.includes(declaration.format.field))throw inconsistent(`format field ${declaration.format.field} is not a required integer of ${declaration.parts[format]!.definition}`);
 try{new RegExp(declaration.key,"u");}catch{throw inconsistent(`key ${declaration.key} is not a regular expression`);}
 if(!declaration.key.startsWith("^")||!declaration.key.endsWith("$"))throw inconsistent(`key ${declaration.key} is not anchored`);
 return declaration;
}

const referencesV1=(node:unknown,found:Set<string>):void=>{
 if(Array.isArray(node)){for(const item of node)referencesV1(item,found);return;}
 if(node===null||typeof node!=="object")return;
 for(const [key,value] of Object.entries(node))if(key==="$ref"&&typeof value==="string"){const name=/^#\/definitions\/([^/]+)/u.exec(value)?.[1];if(name!==undefined)found.add(name);}else referencesV1(value,found);
};
/** 🕸️ Every definition `roots` reach through `$ref`, the roots included, sorted. */
export function persistedRecordClosureV1(schema:PersistedRecordSchemaV1,roots:readonly string[]):string[]{
 const seen=new Set<string>(),queue=[...roots];
 while(queue.length){const name=queue.shift()!;if(seen.has(name))continue;seen.add(name);const found=new Set<string>();referencesV1(schema.definitions[name],found);queue.push(...found);}
 return [...seen].sort();
}

const canonicalV1=(value:unknown):unknown=>Array.isArray(value)?value.map(canonicalV1):value!==null&&typeof value==="object"?Object.fromEntries(Object.entries(value).filter(([key])=>key!=="description").sort(([a],[b])=>a<b?-1:1).map(([key,item])=>[key,canonicalV1(item)])):value;
/** 🫆️ The fingerprint of a record format: SHA-256 of the canonical JSON (keys sorted, descriptions left out) of every definition its versioned parts reach. */
export function persistedRecordFingerprintV1(schema:PersistedRecordSchemaV1,declaration:PersistedRecordDeclarationV1):string{
 const closure=persistedRecordClosureV1(schema,declaration.parts.filter(part=>part.versioned).map(part=>part.definition));
 return createHash("sha256").update(JSON.stringify(canonicalV1(Object.fromEntries(closure.map(name=>[name,schema.definitions[name]]))))).digest("hex");
}

const pascalV1=(text:string)=>text.replace(/(^|-)([a-z0-9])/gu,(_,__,letter:string)=>letter.toUpperCase());
const upperV1=(text:string)=>text.charAt(0).toUpperCase()+text.slice(1);
const propertyV1=(key:string)=>/^[A-Za-z_$][A-Za-z0-9_$]*$/u.test(key)?key:JSON.stringify(key);
const typeV1=(node:unknown,name:(definition:string)=>string):string=>{
 if(node===null||typeof node!=="object")return "unknown";
 const schema=node as Record<string,unknown>;
 if(typeof schema.$ref==="string"){const found=/^#\/definitions\/([^/]+)$/u.exec(schema.$ref);return found?name(found[1]!):"unknown";}
 if(Object.hasOwn(schema,"const"))return JSON.stringify(schema.const);
 if(Array.isArray(schema.enum))return schema.enum.map(item=>JSON.stringify(item)).join("|");
 for(const key of ["anyOf","oneOf"])if(Array.isArray(schema[key]))return (schema[key] as unknown[]).map(item=>typeV1(item,name)).join("|");
 const kinds=Array.isArray(schema.type)?schema.type as string[]:typeof schema.type==="string"?[schema.type]:[];
 if(!kinds.length)return "unknown";
 return kinds.map(kind=>{
  if(kind==="string")return "string";
  if(kind==="integer"||kind==="number")return "number";
  if(kind==="boolean")return "boolean";
  if(kind==="null")return "null";
  if(kind==="array")return `readonly (${typeV1(schema.items,name)})[]`;
  if(kind==="object"){
   const properties=Object.entries((schema.properties??{}) as Record<string,unknown>),required=new Set((schema.required??[]) as string[]);
   if(!properties.length&&schema.additionalProperties!==false)return `Readonly<Record<string,${typeof schema.additionalProperties==="object"?typeV1(schema.additionalProperties,name):"unknown"}>>`;
   return `Readonly<{${properties.map(([key,value])=>`${propertyV1(key)}${required.has(key)?"":"?"}:${typeV1(value,name)}`).join(";")}}>`;
  }
  return "unknown";
 }).join("|");
};

/** 🧭️ What the generator writes into the module it emits: where the generated file imports the runtime of persisted records from, and where its schema is, both relative to the generated file, and the command that regenerates it. */
export type PersistedRecordSourceV1=Readonly<{runtime:string;schema:string;command:string}>;

/** 🏭️ The TypeScript module of one persisted record: its types (one per definition its parts reach), its layout constant, its paths, its writer (every part in declared order, each validated first, the format identity written by the codec itself), one writer per part that is rewritten alone, its reader and its removal (reverse declared order). Pure: the same declaration always gives the same text. */
export function generatePersistedRecordCodecV1(schema:PersistedRecordSchemaV1,definition:string,source:PersistedRecordSourceV1):string{
 const declaration=requirePersistedRecordDeclarationV1(schema,definition),fingerprint=persistedRecordFingerprintV1(schema,declaration);
 if(fingerprint!==declaration.format.fingerprint)throw persistedRecordErrorV1("fingerprint",{record:declaration.id,fingerprint});
 const stem=`${pascalV1(declaration.id)}Record`,lower=stem.charAt(0).toLowerCase()+stem.slice(1),name=(item:string)=>`${stem}${item}V1`;
 const closure=persistedRecordClosureV1(schema,declaration.parts.map(part=>part.definition)),format=declaration.parts.find(part=>part.name===declaration.format.part)!,data=declaration.parts.filter(part=>part!==format);
 const key=JSON.stringify(declaration.key),record=JSON.stringify(declaration.id),folder=JSON.stringify(declaration.folder),pathOf=(part:PersistedRecordPartV1)=>`join(directory,${folder},\`\${key}${part.suffix}\`)`;
 const requireKey=`if(!${lower}KeyPatternV1.test(key))throw persistedRecordKeyRefusalV1(${record},key,${key});`;
 const checked=(part:PersistedRecordPartV1,value:string)=>`if(!ports.valid(${JSON.stringify(part.definition)},${value}))throw persistedRecordRefusalV1(${record},key,${JSON.stringify(part.name)},${JSON.stringify(part.definition)});`;
 const lines=[
  `/** 🤖️ Generated from the declaration \`${definition}\` of \`${source.schema}\` by the persisted-record generator: the writer and the reader of the record \`${declaration.id}\` (${declaration.title.en} / ${declaration.title.de}). Do not edit; regenerate with \`${source.command}\`.`,
  ` * @see ${source.schema}`,
  ` * @see ${source.runtime} */`,
  `import {join} from "node:path";`,
  `import {persistedRecordKeyRefusalV1,persistedRecordRefusalV1,type PersistedRecordPortsV1,type PersistedRecordReadV1} from ${JSON.stringify(source.runtime)};`,
  ``,
  ...closure.map(item=>`/** 🧬️ \`${item}\` of the schema. */\nexport type ${name(item)}=${typeV1(schema.definitions[item],item=>name(item))};`),
  `/** 🧩️ The parts a writer gives and a reader returns; the format identity \`${format.name}\` is the codec's own. */`,
  `export type ${name("Parts")}=Readonly<{${data.map(part=>`${part.name}${part.presence==="required"?"":"?"}:${name(part.definition)}`).join(";")}}>;`,
  `/** 🗂️ The paths of the files of one record. */`,
  `export type ${name("Paths")}=Readonly<{${declaration.parts.map(part=>`${part.name}:string`).join(";")}}>;`,
  `/** 📐️ The declared layout of the record. */`,
  `export const ${lower}V1=Object.freeze({id:${record},folder:${folder},key:${key},index:${JSON.stringify(declaration.index)},formatPart:${JSON.stringify(format.name)},formatField:${JSON.stringify(declaration.format.field)},version:${declaration.format.version},fingerprint:${JSON.stringify(fingerprint)},suffixes:Object.freeze({${declaration.parts.map(part=>`${part.name}:${JSON.stringify(part.suffix)}`).join(",")}})} as const);`,
  `const ${lower}KeyPatternV1=new RegExp(${key},"u");`,
  ``,
  `/** 🗂️ The files of the record \`key\` in \`directory\`. */`,
  `export function ${lower}PathsV1(directory:string,key:string):${name("Paths")}{`,
  ` ${requireKey}`,
  ` return Object.freeze({${declaration.parts.map(part=>`${part.name}:${pathOf(part)}`).join(",")}});`,
  `}`,
  ``,
  `/** 🔑️ The key of the record whose index file is \`file\` (a name in the folder), \`undefined\` for any other file. */`,
  `export function ${lower}KeyV1(file:string):string|undefined{`,
  ` if(!file.endsWith(${JSON.stringify(declaration.parts.find(part=>part.name===declaration.index)!.suffix)}))return undefined;`,
  ` const key=file.slice(0,-${declaration.parts.find(part=>part.name===declaration.index)!.suffix.length});return ${lower}KeyPatternV1.test(key)?key:undefined;`,
  `}`,
  ``,
  `/** ✍️ Writes the whole record \`key\`: every part in declared order (${declaration.parts.map(part=>part.name).join(", ")}), each validated before anything is written, an absent optional part removed. */`,
  `export function write${stem}V1(ports:PersistedRecordPortsV1,directory:string,key:string,parts:${name("Parts")}):void{`,
  ` const paths=${lower}PathsV1(directory,key),identity={${propertyV1(declaration.format.field)}:${declaration.format.version}};`,
  ` ${checked(format,"identity")}`,
  ...data.map(part=>` ${part.presence==="required"?checked(part,`parts.${part.name}`):`if(parts.${part.name}!==undefined){${checked(part,`parts.${part.name}`)}}`}`),
  ...declaration.parts.map(part=>part===format?` ports.write(paths.${part.name},identity);`:part.presence==="required"?` ports.write(paths.${part.name},parts.${part.name});`:` if(parts.${part.name}===undefined)ports.remove(paths.${part.name});else ports.write(paths.${part.name},parts.${part.name});`),
  `}`,
  ...data.flatMap(part=>[
   ``,
   `/** ✍️ Rewrites only the part \`${part.name}\` of the record \`key\`, validated first; the other parts stay as they are. */`,
   `export function write${stem}${upperV1(part.name)}V1(ports:PersistedRecordPortsV1,directory:string,key:string,value:${name(part.definition)}):void{`,
   ` const paths=${lower}PathsV1(directory,key);`,
   ` ${checked(part,"value")}`,
   ` ports.write(paths.${part.name},value);`,
   `}`,
  ]),
  ``,
  `/** 📖️ Reads the record \`key\`: current when \`${format.name}\` says format ${declaration.format.version} and every required part matches its definition (an optional part that does not is left out); any other record is foreign, with the index value and the format it declares. */`,
  `export function read${stem}V1(ports:PersistedRecordPortsV1,directory:string,key:string):PersistedRecordReadV1<${name("Parts")}>{`,
  ` const paths=${lower}PathsV1(directory,key),identity=ports.read(paths.${format.name}),value=ports.read(paths.${declaration.index});`,
  ` const format=ports.valid(${JSON.stringify(format.definition)},identity)?(identity as {${propertyV1(declaration.format.field)}:number}).${declaration.format.field}:undefined;`,
  ` const foreign=()=>Object.freeze({kind:"foreign" as const,key,value,format});`,
  ` if(format!==${declaration.format.version})return foreign();`,
  ...data.map(part=>part.name===declaration.index?` if(!ports.valid(${JSON.stringify(part.definition)},value))return foreign();`:part.presence==="required"?` const ${part.name}Value=ports.read(paths.${part.name});if(!ports.valid(${JSON.stringify(part.definition)},${part.name}Value))return foreign();`:` const ${part.name}Value=ports.read(paths.${part.name});`),
  ` return Object.freeze({kind:"current" as const,key,parts:Object.freeze({${data.map(part=>part.name===declaration.index?`${part.name}:value as ${name(part.definition)}`:part.presence==="required"?`${part.name}:${part.name}Value as ${name(part.definition)}`:`...ports.valid(${JSON.stringify(part.definition)},${part.name}Value)?{${part.name}:${part.name}Value as ${name(part.definition)}}:{}`).join(",")}})});`,
  `}`,
  ``,
  `/** 🧹️ Removes every file of the record \`key\` in reverse declared order (${[...declaration.parts].reverse().map(part=>part.name).join(", ")}), so no reader sees the index without the parts written before it. */`,
  `export function remove${stem}V1(ports:PersistedRecordPortsV1,directory:string,key:string):void{`,
  ` const paths=${lower}PathsV1(directory,key);`,
  ...[...declaration.parts].reverse().map(part=>` ports.remove(paths.${part.name});`),
  `}`,
  ``,
 ];
 return lines.join("\n");
}
