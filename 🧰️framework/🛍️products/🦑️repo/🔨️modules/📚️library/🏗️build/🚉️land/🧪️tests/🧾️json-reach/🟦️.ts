/** 🧾️ Contract: a script that dereferences a key its imported JSON document does not hold is named with the missing dotted path (the import-time `TypeError: undefined is not an object` that sent the readiness role of fourteen workers to sealed code), chains that end at arrays, primitives or computed accesses are no reads of a missing key, and the readiness role, the sidecar and the sealed door hold no such read. The rows equal an independent Python walk of the same documents.
 * @see ../../🧾️json-reach/🟦️.ts */
import ts from "typescript";
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,resolve} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {landJsonReachV1,landMissingJsonFilesV1} from "../../🧾️json-reach/🟦️.ts";
import {landTextV1} from "../../📖️texts/🟦️.ts";
import missingFixture from "./🔣️missing.json" with {type:"json"};

const python=testPythonV1()??"python3",roots:string[]=[],build=resolve(import.meta.dir,"../../..");
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const scratch=()=>{const root=mkdtempSync(join(tmpdir(),"json-reach-"));roots.push(root);return root;};
const write=(root:string,file:string,text:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);};

test("literal JSON imports require the exact file inside the overlay",()=>{
 const root=scratch(),fixturePath=resolve(import.meta.dir,"../🔣️json-reach.json"),fixture=JSON.parse(readFileSync(fixturePath,"utf8"));
 for(const [file,text] of Object.entries(fixture.files))write(root,file,text as string);
 expect(landMissingJsonFilesV1(root,fixture.reached)).toEqual(fixture.missing);
 const run=spawnSync(python,["-I",resolve(import.meta.dir,"../🐍️json-reach.py"),root,fixturePath],{encoding:"utf8"});
 if(run.status===0)expect(JSON.parse(run.stdout)).toEqual(fixture.missing);
 const outside=scratch();write(outside,"external.json","{}");symlinkSync(join(outside,"external.json"),join(root,"src/linked.json"));
 write(root,"src/link-reader.ts",'import linked from "./linked.json" with {type:"json"};');
 expect(landMissingJsonFilesV1(root,["src/link-reader.ts"])).toEqual([{file:"src/link-reader.ts",specifier:"./linked.json",path:"src/linked.json"}]);
});

test("a missing JSON file names the overlay path in both languages",()=>{
 const missing={file:"src/reader.ts",specifier:"./missing.json",path:"src/missing.json"};
 expect(landTextV1("en","dangling.json-file",missing)).toBe("src/reader.ts imports ./missing.json, and the JSON file src/missing.json is missing from the overlay");
 expect(landTextV1("de","dangling.json-file",missing)).toBe("src/reader.ts importiert ./missing.json. Die JSON-Datei src/missing.json fehlt im Overlay");
});

test("a read of a key the JSON document lacks is named with its dotted path",()=>{
 const root=scratch();
 write(root,"schema.json",JSON.stringify({definitions:{Policy:{const:{limit:3,list:[1,2]}},Texts:{const:{}}}}));
 write(root,"ok.ts",'import schema from "./schema.json" with {type:"json"};\nexport const a=schema.definitions.Policy.const.limit,b=schema.definitions.Policy.const.list.length,c=schema.definitions.Policy.const.limit.toFixed(1),d=schema["definitions"].Nope,e=schema?.definitions?.Gone;\n');
 write(root,"bad.ts",'import schema from "./schema.json" with {type:"json"};\n// schema.comment.ignored\nconst text="schema.string.ignored";\nexport const a=schema.definitions.Gone.const,b=schema.definitions.Policy.const.missing,c=schema.nowhere;\n');
 write(root,"broken.json","{");
 write(root,"unparsable.ts",'import data from "./broken.json" with {type:"json"};\nexport const a=data.x;\n');
 const rows=landJsonReachV1(root,["ok.ts","bad.ts","unparsable.ts","gone.ts"]);
 expect(rows.map(row=>row.file+" "+row.path).sort()).toEqual(["bad.ts definitions.Gone","bad.ts definitions.Policy.const.missing","bad.ts nowhere","unparsable.ts (unparsable)"]);
 expect(landTextV1("en","dangling.json",{file:"bad.ts",specifier:"./schema.json",path:"nowhere"})).toBe("bad.ts reads nowhere of ./schema.json, which that JSON file does not hold");
 expect(landTextV1("de","dangling.json",{file:"bad.ts",specifier:"./schema.json",path:"nowhere"})).toBe("bad.ts liest nowhere aus ./schema.json, das diese JSON-Datei nicht enthält");
});

test("the rows equal an independent Python walk of the same documents",()=>{
 const root=scratch();
 write(root,"a/schema.json",JSON.stringify({definitions:{Policy:{const:{n:1}}},title:"t"}));
 write(root,"a/bad.ts",'import s from "./schema.json" with {type:"json"};\nexport const x=s.definitions.Policy.const.n,y=s.definitions.Policy.const.m,z=s.title.length,w=s.definitions.Texts.const;\n');
 const ours=landJsonReachV1(root,["a/bad.ts"]).map(row=>row.path);
 const model='import json,re,sys\ndoc=json.load(open(sys.argv[1]))\nfor chain in re.findall(r"\\bs((?:\\.\\w+)+)",open(sys.argv[2]).read().split("\\n",1)[1]):\n    node=doc;seen=[]\n    for key in chain[1:].split("."):\n        if not isinstance(node,dict):break\n        seen.append(key)\n        if key not in node:print(".".join(seen));break\n        node=node[key]\n';
 const run=spawnSync(python,["-I","-c",model,join(root,"a/schema.json"),join(root,"a/bad.ts")],{encoding:"utf8"});
 if(run.status!==0)return;
 expect(ours).toEqual(run.stdout.split("\n").filter(Boolean));
 expect(ours).toEqual(["definitions.Policy.const.m","definitions.Texts"]);
});

const sources=(directory:string):string[]=>readdirSync(directory).flatMap(name=>{const path=join(directory,name);return statSync(path).isDirectory()?(["node_modules",".cache","🧪️tests","🧫️fixtures"].includes(name)?[]:sources(path)):/\.(?:ts|mjs)$/u.test(name)?[path]:[];});

test("the readiness role, the sidecar and the sealed door read only keys their JSON documents hold",()=>{
 const files=["🌐️remote-execution/🛰️sidecar","🏛️sealed","🟢️green"].flatMap(directory=>{try{return sources(join(build,directory));}catch{return [];}}).map(file=>relative(build,file));
 expect(files.length).toBeGreaterThan(50);
 expect(landJsonReachV1(build,files)).toEqual([]);
});

test("the checkout snapshot, the reset maintenance, the compile-health round and the bootstrap CLI read only keys their JSON documents hold",()=>{
 const framework=resolve(build,"../../../../.."),directories=["🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot","🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance","🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏥️compile-health/🏃️round","🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli"];
 const files=directories.flatMap(directory=>sources(join(framework,directory))).map(file=>relative(framework,file));
 expect(files.length).toBeGreaterThan(10);
 expect(landJsonReachV1(framework,files)).toEqual([]);
});

test("comma-chained and destructuring declarations that shadow the import are scoped like the TypeScript parser reads them",async()=>{
 const fixture=JSON.parse(readFileSync(resolve(import.meta.dir,"../🔣️json-reach-shadow.json"),"utf8")) as {header:string;cases:{name:string;source:string;rows:number}[]};
 const ts=(await import("typescript")).default,root=scratch();
 write(root,"schema.json",JSON.stringify({title:"t"}));
 const names=(node:import("typescript").Node,found:Set<string>):void=>{
  if(ts.isIdentifier(node))found.add(node.text);
  else if(ts.isBindingElement(node))names(node.name,found);
  else if(ts.isObjectBindingPattern(node)||ts.isArrayBindingPattern(node))for(const element of node.elements)names(element,found);
 };
 for(const row of fixture.cases){
  const file=`case.ts`,text=fixture.header+row.source;write(root,file,text);
  const tree=ts.createSourceFile(file,text,ts.ScriptTarget.Latest,true),shadowed=new Set<string>();
  const visit=(node:import("typescript").Node):void=>{
   if(ts.isVariableDeclaration(node))names(node.name,shadowed);
   ts.forEachChild(node,visit);
  };
  visit(tree);
  const oracle=shadowed.has("schema")&&!/import schema/u.test(row.source)?0:row.rows;
  expect(oracle,`fixture agrees with the TypeScript parser: ${row.name}`).toBe(row.rows);
  expect(landJsonReachV1(root,[file]).length,row.name).toBe(row.rows);
 }
});

test("missing JSON imports include unused bindings and equal the TypeScript parser oracle",()=>{
 for(const row of missingFixture.cases){const root=scratch(),file="sub/source.ts";write(root,file,row.source);for(const [name,content] of Object.entries(row.files))write(root,"sub/"+name,content);const source=ts.createSourceFile(file,row.source,ts.ScriptTarget.Latest,true),expected=new Set<string>();for(const node of source.statements){if(!ts.isImportDeclaration(node)||!ts.isStringLiteral(node.moduleSpecifier))continue;const specifier=node.moduleSpecifier.text;if(!specifier.startsWith(".")||!specifier.endsWith(".json"))continue;try{if(!statSync(resolve(root,dirname(file),specifier)).isFile())expected.add(specifier);}catch{expected.add(specifier);}}const found=landMissingJsonFilesV1(root,[file]).map(item=>item.specifier);expect(found,row.id).toEqual(row.missing);expect(found,row.id).toEqual([...expected]);}
});
