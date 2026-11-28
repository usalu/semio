/** 💾️ Contract: a persisted record declaration generates one codec whose writer and reader agree (the round-trip law holds for every sample), whose layout, order, fingerprint, keys and verdicts on disk equal the independent Python model, whose every file Ajv accepts as its definition, and whose generator refuses every inconsistent declaration.
 * @see ./🧫️fixtures/🔣️.json
 * @see ./🐍️oracle/🐍️.py
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,unlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import {requireTestToolV1} from "../../../🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {compileJsonSchemaSubset} from "../../✅️validator/🟦️.ts";
import {generatePersistedRecordCodecV1,persistedRecordClosureV1,persistedRecordFingerprintV1,requirePersistedRecordDeclarationV1,type PersistedRecordPortsV1,type PersistedRecordSchemaV1} from "../🟦️.ts";
import {persistedRecordRoundTripLawV1,type PersistedRecordCodecV1} from "../🧪️testing/⚖️round-trip/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"pr-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const schema=fixture.schema as unknown as PersistedRecordSchemaV1,python=requireTestToolV1("python"),oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url)),runtime=fileURLToPath(new URL("../🟦️.ts",import.meta.url));
const ajv=new Ajv({allErrors:true,strict:false}),third=(definition:string)=>ajv.compile({definitions:fixture.schema.definitions,$ref:`#/definitions/${definition}`});
const own=(definition:string)=>compileJsonSchemaSubset({definitions:fixture.schema.definitions,$ref:`#/definitions/${definition}`});
const writes:string[]=[],removes:string[]=[];
const read=(path:string):unknown=>{try{return JSON.parse(readFileSync(path,"utf8"));}catch{return undefined;}};
const ports:PersistedRecordPortsV1={read,write:(path,value)=>{writes.push(path);mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,JSON.stringify(value));},remove:path=>{removes.push(path);try{unlinkSync(path);}catch{}},valid:(definition,value)=>own(definition).validate(value).length===0};
const model=(value:unknown):any=>{const done=Bun.spawnSync([python,"-I",oracle,JSON.stringify(value)]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout));};
const codecDirectory=fresh(),codecFile=join(codecDirectory,"🟦️.ts");
writeFileSync(codecFile,generatePersistedRecordCodecV1(schema,fixture.definition,{runtime,schema:"fixture",command:"test"}));
const generated=await import(codecFile) as any;
const codec:PersistedRecordCodecV1<any>={paths:generated.leaseRecordPathsV1,write:generated.writeLeaseRecordV1,writePart:{row:generated.writeLeaseRecordRowV1,stats:generated.writeLeaseRecordStatsV1},read:generated.readLeaseRecordV1,remove:generated.removeLeaseRecordV1};
const disk=fixture.disk.map(item=>({...item,valid:Object.fromEntries(Object.entries(item.files).map(([part,value])=>[part,typeof value!=="string"&&third(fixture.schema.definitions.LeaseRecord.const.parts.find(each=>each.name===part)!.definition)(value)]))}));
const expected=model({schema:fixture.schema,definition:fixture.definition,key:"abcd",files:fixture.keys.map(item=>item.file),disk});

test("the declaration's closure, fingerprint and order equal the independent model and the fixture",()=>{
 const declaration=requirePersistedRecordDeclarationV1(schema,fixture.definition);
 expect(persistedRecordClosureV1(schema,declaration.parts.map(part=>part.definition))).toEqual(expected.closure);
 expect(expected.closure).toEqual(fixture.closure);expect(expected.versionedClosure).toEqual(fixture.versionedClosure);
 expect(persistedRecordFingerprintV1(schema,declaration)).toBe(expected.fingerprint);
 expect(declaration.format.fingerprint).toBe(expected.fingerprint);
 expect(expected.writeOrder).toEqual(fixture.writeOrder);expect(expected.removeOrder).toEqual(fixture.removeOrder);
 expect(generated.leaseRecordV1.fingerprint).toBe(expected.fingerprint);expect(generated.leaseRecordV1.version).toBe(3);
});

test("generation is pure: the same declaration gives the same text",()=>{
 expect(generatePersistedRecordCodecV1(schema,fixture.definition,{runtime,schema:"fixture",command:"test"})).toBe(readFileSync(codecFile,"utf8"));
});

test("the paths and keys of a record equal the model; a key outside the pattern is refused before any file is touched",()=>{
 const root=fresh(),paths=codec.paths(root,"abcd");
 expect(Object.fromEntries(Object.entries(paths).map(([part,path])=>[part,path.slice(root.length+1).split("\\").join("/")]))).toEqual(expected.paths);
 expect(fixture.keys.map(item=>({file:item.file,key:generated.leaseRecordKeyV1(item.file)??null}))).toEqual(expected.keys);
 expect(expected.keys).toEqual(fixture.keys);
 for(const key of ["../evil","ab","ABCD"])expect(()=>codec.paths(root,key)).toThrow(/key|Schlüssel/u);
});

test("the round-trip law holds for every sample: save → load → equal, part rewrites, removal, foreign isolation, coverage",()=>{
 expect(persistedRecordRoundTripLawV1({schema,declaration:requirePersistedRecordDeclarationV1(schema,fixture.definition),codec,ports,directory:fresh(),samples:fixture.samples as any})).toEqual([]);
});

test("the law catches a reader that drifted from its writer, a writer that skips the format identity and samples that leave a field unsaved",()=>{
 const declaration=requirePersistedRecordDeclarationV1(schema,fixture.definition),law=(drifted:PersistedRecordCodecV1<any>,samples=fixture.samples)=>persistedRecordRoundTripLawV1({schema,declaration,codec:drifted,ports,directory:fresh(),samples:samples as any});
 const dropping={...codec,read:(...args:Parameters<typeof codec.read>)=>{const answer=codec.read(...args);if(answer.kind!=="current")return answer;const{quiet:_,...row}=answer.parts.row;return{...answer,parts:{...answer.parts,row}};}};
 expect(law(dropping).some(line=>line.endsWith("save → load → equal"))).toBe(true);
 const unversioned={...codec,write:(...args:Parameters<typeof codec.write>)=>{codec.write(...args);ports.remove(codec.paths(args[1],args[2]).format!);}};
 expect(law(unversioned).some(line=>line.endsWith("save → load answers a current record"))).toBe(true);
 expect(law(codec,fixture.samples.slice(0,1))).toContain("coverage: no sample saves row.holder");
});

test("the writer writes in declared order and removes in reverse, and Ajv accepts every file it leaves",()=>{
 const root=fresh(),sample=fixture.samples[1]!;writes.length=0;removes.length=0;
 codec.write(ports,root,sample.key,sample.parts);
 const paths=codec.paths(root,sample.key),names=(list:string[])=>list.map(path=>Object.entries(paths).find(([,each])=>each===path)![0]);
 expect(names(writes)).toEqual(expected.writeOrder);
 for(const part of fixture.schema.definitions.LeaseRecord.const.parts){const validate=third(part.definition),value=read(paths[part.name]!);expect(validate(value),`${part.name}: ${JSON.stringify(validate.errors)}`).toBe(true);}
 codec.remove(ports,root,sample.key);expect(names(removes)).toEqual(expected.removeOrder);
});

test("every file set on disk gets the verdict of the model; the in-repo validator agrees with Ajv on every file",()=>{
 const root=fresh();
 disk.forEach((item,position)=>{
  const paths=codec.paths(root,item.key);
  for(const [part,value] of Object.entries(item.files)){mkdirSync(join(paths[part]!,".."),{recursive:true});writeFileSync(paths[part]!,typeof value==="string"?value:JSON.stringify(value));if(typeof value!=="string")expect(ports.valid(fixture.schema.definitions.LeaseRecord.const.parts.find(each=>each.name===part)!.definition,value),`${item.name}: ${part}`).toBe(item.valid[part]);}
  const answer=codec.read(ports,root,item.key),want=expected.disk[position];
  expect({kind:answer.kind,format:answer.format??(answer.kind==="current"?3:null)},item.name).toEqual({kind:want.kind,format:want.format});
  expect({kind:want.kind,format:want.format},item.name).toEqual({kind:item.kind,format:item.format});
  if(answer.kind==="current"){expect(answer.parts,item.name).toEqual(want.parts);expect(want.parts,item.name).toEqual(item.parts);}
  else expect(answer.value??null,item.name).toEqual(want.value);
 });
});

test("the writer refuses a part that does not match its definition and leaves no file",()=>{
 const root=fresh();
 expect(()=>codec.write(ports,root,"bad00001",{row:{id:"bad00001",owner:0,startedAtMs:0}})).toThrow(/Lease/u);
 expect(()=>codec.write(ports,root,"bad00002",{row:{id:"bad00002",owner:1,startedAtMs:0},stats:{peak:1}})).toThrow(/LeaseStats/u);
 for(const key of ["bad00001","bad00002"])for(const path of Object.values(codec.paths(root,key)))expect(read(path)).toBeUndefined();
});

test("every inconsistent declaration is refused with its reason, in English and German",()=>{
 for(const item of fixture.refusedDeclarations){
  const declaration=structuredClone(fixture.schema.definitions.LeaseRecord.const) as any,change=item.change as any;
  if(change.delete)delete declaration[change.delete];
  if(change.part!==undefined)Object.assign(declaration.parts[change.part],change.set);
  else if(change.set)Object.assign(declaration,change.set);
  if(change.swap)[declaration.parts[change.swap[0]],declaration.parts[change.swap[1]]]=[declaration.parts[change.swap[1]],declaration.parts[change.swap[0]]];
  if(change.format)Object.assign(declaration.format,change.format);
  const changed={definitions:{...fixture.schema.definitions,LeaseRecord:{const:declaration}}} as PersistedRecordSchemaV1;
  let error:any;try{generatePersistedRecordCodecV1(changed,"LeaseRecord",{runtime,schema:"fixture",command:"test"});}catch(caught){error=caught;}
  expect(error?.reason,item.name).toBe(item.reason);
  expect(error.texts.en.length>0&&error.texts.de.length>0&&error.texts.en!==error.texts.de,item.name).toBe(true);
 }
});
