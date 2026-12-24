import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {inflateRawSync} from "node:zlib";
import {extractExpressCatalog} from "../../🛠️extract/🟦️.ts";
import {encodeCatalogPack,decodeCatalogPack,decodeCatalogPayload} from "../../🛠️extract/📦️pack.ts";
const bytes=(url:string):Uint8Array=>new Uint8Array(readFileSync(new URL(url,import.meta.url))),retained=(url:string)=>{const{validation:_validation,...rest}=JSON.parse(readFileSync(new URL(url,import.meta.url),"utf8"));return rest;};
const standards=[["2x3","../../../🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/"],["4","../../../🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📚️catalog/"],["4x3","../../../🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📚️catalog/"]] as const;
test("minimal fixture decodes to its neutral JSON and regenerates its payload",()=>{const pack=bytes("./🧫️fixtures/minimal/catalog.ifcpack"),expected=retained("./🧫️fixtures/minimal/🔣️.json");assert.deepEqual(decodeCatalogPack(pack),expected);assert.deepEqual(inflateRawSync(encodeCatalogPack(expected)),inflateRawSync(pack));});
for(const[id,dir]of standards)test(`IFC ${id} committed resource packs exactly its neutral JSON and stays inside the source boundary`,()=>{const pack=bytes(dir+"catalog.ifcpack"),expected=retained(dir+"🔣️.json");assert.deepEqual(decodeCatalogPack(pack),expected);assert.deepEqual(inflateRawSync(encodeCatalogPack(expected)),inflateRawSync(pack));assert.ok(pack.length<131072);assert.deepEqual(decodeCatalogPayload(inflateRawSync(pack)),expected);});
test("hostile payloads are refused",()=>{const payload=inflateRawSync(bytes("./🧫️fixtures/minimal/catalog.ifcpack"));assert.throws(()=>decodeCatalogPayload(payload.subarray(0,payload.length-1)),/truncated|index/);assert.throws(()=>decodeCatalogPayload(Uint8Array.from([...payload,0])),/trailing/);assert.throws(()=>decodeCatalogPayload(Uint8Array.from([0,...payload.subarray(1)])),/magic/);});
const sources=[["2x3","IFC2X3_TC1.exp"],["4","IFC4.exp"],["4x3","IFC4X3_ADD2.exp"]] as const;
for(const[id,exp]of sources){const dir=standards.find(row=>row[0]===id)![1];test(`IFC ${id} extractor reproduces the committed neutral JSON from the pinned EXPRESS source`,()=>{const text=readFileSync(new URL(dir+exp,import.meta.url),"utf8"),manifest=JSON.parse(readFileSync(new URL(dir+"source.json",import.meta.url),"utf8")),{validation:_validation,...expected}=JSON.parse(readFileSync(new URL(dir+"🔣️.json",import.meta.url),"utf8")),{validation:_extracted,...extracted}=extractExpressCatalog(text,manifest);assert.deepEqual(extracted,expected);});}
for(const[id,dir]of standards)test(`IFC ${id} committed resource agrees with IfcOpenShell on inheritance, attributes, enumerations and selects`,()=>{
 const{entities,types}=decodeCatalogPack(bytes(dir+"catalog.ifcpack")),reference=JSON.parse(readFileSync(new URL(`./🧫️fixtures/ifcopenshell/${id}.json`,import.meta.url),"utf8")) as {implementation:string;entities:Record<string,[string|null,boolean,string[],number[]]>;enumerations:Record<string,string[]>;selects:Record<string,string[]>};
 assert.equal(reference.implementation,"IfcOpenShell");assert.deepEqual(Object.keys(entities).sort(),Object.keys(reference.entities).sort());
 const spelled=(attributes:{name:string;optional:boolean}[]):string[]=>attributes.map(a=>a.name+(a.optional?"?":"")),inherited=(name:string|null):string[]=>name?[...inherited(reference.entities[name]![0]),...reference.entities[name]![2]]:[];
 for(const[name,[supertype,abstract,own,derived]]of Object.entries(reference.entities)){const entity=entities[name]!;assert.deepEqual([entity.supertype?.toUpperCase()??null,entity.abstractEntity,spelled(entity.attributes),spelled(entity.allAttributes),entity.allAttributes.flatMap((a,index)=>a.derived?[index]:[])],[supertype,abstract,own,inherited(name),derived],name);}
 const members=(kind:string):[string,string[]][]=>Object.entries(types).filter(([,type])=>type.kind===kind).map(([name,type])=>[name,type.members.map(member=>member.toUpperCase())]);
 assert.deepEqual(Object.fromEntries(members("enum")),Object.fromEntries(Object.entries(reference.enumerations).map(([name,rows])=>[name,rows.map(row=>row.toUpperCase())])));
 assert.deepEqual(Object.fromEntries(members("select").map(([name,rows])=>[name,rows.sort()])),reference.selects);
});
