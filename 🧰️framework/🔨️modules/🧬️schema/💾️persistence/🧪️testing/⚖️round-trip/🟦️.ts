/** ⚖️ The round-trip law of a generated persisted-record codec, independent of the record: save → load → equal for every sample, part rewrites, removal, isolation of foreign records (no or another format identity, an index value of another shape) and coverage of every declared property by the samples. Answers the broken laws; an empty list is a pass.
 * @see ../../🟦️.ts */
import type {PersistedRecordDeclarationV1,PersistedRecordPortsV1,PersistedRecordReadV1,PersistedRecordSchemaV1} from "../../🟦️.ts";

/** 🧩️ The functions of one generated codec, as the law drives them. */
export type PersistedRecordCodecV1<Parts>=Readonly<{
 paths:(directory:string,key:string)=>Readonly<Record<string,string>>;
 write:(ports:PersistedRecordPortsV1,directory:string,key:string,parts:Parts)=>void;
 writePart:Readonly<Record<string,(ports:PersistedRecordPortsV1,directory:string,key:string,value:never)=>void>>;
 read:(ports:PersistedRecordPortsV1,directory:string,key:string)=>PersistedRecordReadV1<Parts>;
 remove:(ports:PersistedRecordPortsV1,directory:string,key:string)=>void;
}>;
/** 🧪️ One sample record of the law. */
export type PersistedRecordSampleV1<Parts>=Readonly<{name:string;key:string;parts:Parts}>;

const canonicalV1=(value:unknown):string=>JSON.stringify(value,(_,item)=>item!==null&&typeof item==="object"&&!Array.isArray(item)?Object.fromEntries(Object.entries(item).sort(([a],[b])=>a<b?-1:1)):item);

/** ⚖️ Runs the law in `directory` (an empty folder the caller owns) and answers every broken law as one line. */
export function persistedRecordRoundTripLawV1<Parts extends Readonly<Record<string,unknown>>>(facts:Readonly<{schema:PersistedRecordSchemaV1;declaration:PersistedRecordDeclarationV1;codec:PersistedRecordCodecV1<Parts>;ports:PersistedRecordPortsV1;directory:string;samples:readonly PersistedRecordSampleV1<Parts>[]}>):string[]{
 const {schema,declaration,codec,ports,directory,samples}=facts,broken:string[]=[],formatPart=declaration.format.part,index=declaration.index;
 const expect=(ok:boolean,line:string)=>{if(!ok)broken.push(line);};
 for(const sample of samples){
  const at=(law:string)=>`${sample.name}: ${law}`,paths=codec.paths(directory,sample.key);
  codec.write(ports,directory,sample.key,sample.parts);
  for(const part of declaration.parts){const value=ports.read(paths[part.name]!),given=part.name===formatPart?{[declaration.format.field]:declaration.format.version}:sample.parts[part.name];expect(canonicalV1(value)===canonicalV1(given),at(`the file of ${part.name} holds exactly what was saved`));if(value!==undefined)expect(ports.valid(part.definition,value),at(`the file of ${part.name} matches ${part.definition}`));}
  const read=codec.read(ports,directory,sample.key);
  expect(read.kind==="current",at("save → load answers a current record"));
  if(read.kind==="current")expect(canonicalV1(read.parts)===canonicalV1(sample.parts),at("save → load → equal"));
  for(const part of declaration.parts.filter(part=>part.name!==formatPart&&sample.parts[part.name]!==undefined)){
   codec.writePart[part.name]!(ports,directory,sample.key,sample.parts[part.name] as never);
   const again=codec.read(ports,directory,sample.key);
   expect(again.kind==="current"&&canonicalV1(again.parts)===canonicalV1(sample.parts),at(`rewriting ${part.name} alone keeps the record equal`));
  }
  ports.remove(paths[formatPart]!);
  const unversioned=codec.read(ports,directory,sample.key);
  expect(unversioned.kind==="foreign"&&unversioned.format===undefined&&canonicalV1(unversioned.value)===canonicalV1(sample.parts[index]),at("a record without its format identity is foreign, unversioned, with its index value"));
  ports.write(paths[formatPart]!,{[declaration.format.field]:declaration.format.version+1});
  const newer=codec.read(ports,directory,sample.key);
  expect(newer.kind==="foreign"&&newer.format===declaration.format.version+1,at("a record of another format is foreign with the format it declares"));
  codec.write(ports,directory,sample.key,sample.parts);
  ports.write(paths[index]!,{...(sample.parts[index] as object),"undeclaredField":1});
  const reshaped=codec.read(ports,directory,sample.key);
  expect(reshaped.kind==="foreign"&&reshaped.format===declaration.format.version,at("an index value with an undeclared field is foreign, never read as current"));
  let refused=false;try{codec.write(ports,directory,sample.key,{...sample.parts,[index]:{...(sample.parts[index] as object),"undeclaredField":1}});}catch{refused=true;}
  expect(refused,at("the writer refuses an index value with an undeclared field"));
  codec.remove(ports,directory,sample.key);
  for(const part of declaration.parts)expect(ports.read(paths[part.name]!)===undefined,at(`removal leaves no ${part.name} file`));
 }
 for(const part of declaration.parts.filter(part=>part.name!==formatPart)){
  const definition=schema.definitions[part.definition] as {properties?:Record<string,unknown>}|undefined,declared=Object.keys(definition?.properties??{}),seen=new Set(samples.flatMap(sample=>Object.keys((sample.parts[part.name]??{}) as object)));
  for(const property of declared)expect(seen.has(property),`coverage: no sample saves ${part.name}.${property}`);
  expect(samples.some(sample=>sample.parts[part.name]===undefined)||part.presence==="required",`coverage: no sample leaves out the optional part ${part.name}`);
 }
 return broken;
}
