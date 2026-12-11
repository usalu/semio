import {readFileSync,readdirSync,statSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {deepStrictEqual,strictEqual} from "node:assert";
import {createHash} from "node:crypto";
import {inflateRawSync} from "node:zlib";
const cut=process.argv[2];if(!cut)throw Error("held source root required");
const ifc=join(cut,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),extract=join(ifc,"📚️catalog/🛠️extract");
const {decodeCatalogPack,encodeCatalogPack,decodeCatalogPayload}=await import(pathToFileURL(join(extract,"📦️pack.ts")).href);
const {extractExpressCatalog}=await import(pathToFileURL(join(extract,"🟦️.ts")).href);
const {renderRustCatalog}=await import(pathToFileURL(join(extract,"🦀️render.ts")).href);
const policy=JSON.parse(readFileSync(join(cut,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"),"utf8"));
let mismatches=0;
for(const relative of ["🔖️2x3/🪆️subsets/🧱️base","4️⃣4/🪆️subsets/✳️any","🔖️4x3/🪆️subsets/✳️any"].filter(value=>!process.argv[3]||value.startsWith(process.argv[3]!))){
 const directory=join(ifc,"🏅️standards",relative,"🧬️schema/📚️catalog"),manifest=JSON.parse(readFileSync(join(directory,"source.json"),"utf8")),names=readdirSync(directory).filter(name=>name.endsWith(".exp"));
 strictEqual(names.length,1);const text=readFileSync(join(directory,names[0]!),"utf8"),meta=JSON.parse(readFileSync(join(directory,"🔣️.json"),"utf8")),pack=readFileSync(join(directory,"catalog.ifcpack"));
 strictEqual(createHash("sha256").update(text).digest("hex"),manifest.source.sha256);const extracted=extractExpressCatalog(text,manifest);const {validation:extractedValidation,...extractedRetained}=extracted;const {validation:retainedValidation,...retainedMetadata}=meta;deepStrictEqual(extractedRetained,retainedMetadata);
 const {validation,...expected}=meta,decoded=decodeCatalogPack(pack);deepStrictEqual(decoded,expected);deepStrictEqual(decodeCatalogPayload(inflateRawSync(pack)),expected);deepStrictEqual(Buffer.from(encodeCatalogPack(expected)),pack);
 let ifcopenshell; if(meta.schema==="IFC2X3"){const reference=JSON.parse(readFileSync(join(directory,"🧪️tests/ifcopenshell-reference.json"),"utf8"));strictEqual(reference.implementation,"IfcOpenShell");deepStrictEqual(Object.keys(meta.entities).sort(),Object.keys(reference.entities).map((v:string)=>v.toUpperCase()).sort());deepStrictEqual(Object.keys(meta.types).sort(),reference.types.map((v:string)=>v.toUpperCase()).sort());let checked=0;for(const [name,value] of Object.entries(reference.entities) as [string,{attributes:string[]}][]){const e=decoded.entities[name.toUpperCase()],actual=new Set([...e.allAttributes.map((v:{name:string})=>v.name),...e.derived.map((v:{name:string})=>v.name),...e.inverse.map((v:string)=>/^\w+/.exec(v)?.[0])]);for(const attr of value.attributes){if(!actual.has(attr))throw Error("IfcOpenShell mismatch "+name+"."+attr);checked++;}}strictEqual(checked,1402);ifcopenshell={entityCount:Object.keys(reference.entities).length,typeCount:reference.types.length,attributesChecked:checked};}
 const projection=renderRustCatalog(meta,{maximumSourceBytes:policy.storage.sourceBoundary.maxSourceBytes});const actualAssembler=readFileSync(join(directory,"data.rs"),"utf8"),assemblerMatches=projection.assembler===actualAssembler;
 let bytes=0;const differences=[];for(const component of projection.components){const path=join(directory,"🧩️components",component.folder,"🦀️.rs"),actual=readFileSync(path,"utf8");if(component.rust!==actual){let at=0;while(at<component.rust.length&&at<actual.length&&component.rust[at]===actual[at])at++;differences.push({folder:component.folder,offset:at,generatedBytes:Buffer.byteLength(component.rust),actualBytes:Buffer.byteLength(actual),generatedSha256:createHash("sha256").update(component.rust).digest("hex"),actualSha256:createHash("sha256").update(actual).digest("hex"),generatedContext:component.rust.slice(Math.max(0,at-70),at+100),actualContext:actual.slice(Math.max(0,at-70),at+100),generatedLine:component.rust.slice(0,at).split("\n").length,actualLine:actual.slice(0,at).split("\n").length});mismatches++;}bytes+=statSync(path).size;}
 const first=projection.components.find((row:{kind:string;ordinal:number})=>row.kind==="entities"&&row.ordinal===0);if(!first)throw Error("entity shard missing");const shardNames=[...first.rust.matchAll(/entities\.insert\("([^"]+)"\.into\(\)/g)].map(row=>row[1]!);for(const name of shardNames)deepStrictEqual(decoded.entities[name],meta.entities[name]);
 console.log(JSON.stringify({schema:meta.schema,entities:Object.keys(meta.entities).length,types:Object.keys(meta.types).length,functions:Object.keys(meta.functions).length,rules:Object.keys(meta.rules).length,components:projection.components.length,constructorBytes:bytes,packBytes:pack.length,inflatedBytes:inflateRawSync(pack).length,shardEntries:shardNames.length,shardBytes:Buffer.byteLength(first.rust),ifcopenshell,validationMatches:JSON.stringify(extractedValidation)===JSON.stringify(retainedValidation),assemblerMatches,differences}));
}

if(mismatches)process.exitCode=1;
