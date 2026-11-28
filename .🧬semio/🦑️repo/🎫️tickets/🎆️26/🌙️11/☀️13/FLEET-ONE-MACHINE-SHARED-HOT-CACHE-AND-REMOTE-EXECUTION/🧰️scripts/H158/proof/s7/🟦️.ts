import {expect,test} from "bun:test";
import {readFileSync,readdirSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join,parse,resolve} from "node:path";
import Ajv from "ajv";
import {build} from "esbuild";
import {cacheInternals} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs";
import {withImportEdgeDatasetV1} from "../s9/🟦️.ts";
type PathVector={id:string;prefix:string;segment:string;count:number;suffix:string;utf16:number;admitted:boolean};
const caching=resolve("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🔗️import-edges/📁️paths","../../.."),fixture=JSON.parse(readFileSync(join(caching,"🧪️tests/🧫️fixtures/📁️source-facts/🔣️.json"),"utf8")) as {version:number;paths:PathVector[]};
const schema=JSON.parse(readFileSync(join(caching,"🧬️schema/📁️source-facts/🔣️.json"),"utf8"));

test("source-fact path corpus satisfies the independent strict schema oracle",()=>{
  const validate=new Ajv({strict:true,allErrors:true}).compile(schema);
  expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
  expect(new Set(fixture.paths.map(row=>row.id)).size).toBe(fixture.paths.length);
});

for(const row of fixture.paths)test(`source-fact cache path corpus: ${row.id}`,()=>{
  const base=parse(resolve("/")).root,remaining=row.prefix.length+row.segment.length*row.count-base.length,directory=base+row.segment.repeat(Math.floor(remaining/row.segment.length))+"a".repeat(remaining%row.segment.length)+row.suffix;
  const path=join(directory,"mr","0".repeat(64)+".json");
  expect(Buffer.byteLength(path,"utf16le")/2,row.id).toBe(row.utf16);
  expect(path.length<=256,row.id).toBe(row.admitted);
});

test("source-fact cache root of a genuine dataset admits its fitting record path",()=>withImportEdgeDatasetV1("paths-root",async source=>{
  const root=cacheInternals.moduleSourceRecordCacheRootV1(source);
  expect(root).toBeDefined();
  const path=join(root!,"0".repeat(64)+".json");
  expect(path.length).toBeLessThanOrEqual(256);
  expect([...path].length).toBeLessThanOrEqual(256);
}),120000);

test("source facts resolve current source and leave the source root free of cache files",()=>withImportEdgeDatasetV1("paths-source",async root=>{
  const source="import './leaf.ts';",file="index.ts",hash=createHash("sha256").update(source).digest("hex");
  const imports=new Set<string>();
  await build({stdin:{contents:source,sourcefile:file,loader:"js"},bundle:true,write:false,format:"esm",logLevel:"silent",plugins:[{name:"source-fact-oracle",setup(builder){builder.onResolve({filter:/.*/},args=>{imports.add(args.path);return{path:args.path,external:true};});}}]});
  expect([...imports]).toEqual(["./leaf.ts"]);
  writeFileSync(join(root,file),source);
  for(const temperature of ["cold","warm"]){
    const targets=new Set<string>();
    await cacheInternals.collectImportEdges(root,{caller:[{file,hash}]},{caller:{root:""},leaf:{root:"leaf.ts"}},new Map(),undefined,(_from:string,target:string|undefined)=>{if(target!==undefined)targets.add(target);});
    expect([...targets],temperature).toEqual(["leaf"]);
  }
  expect(readdirSync(root)).toEqual([file]);
}),120000);
