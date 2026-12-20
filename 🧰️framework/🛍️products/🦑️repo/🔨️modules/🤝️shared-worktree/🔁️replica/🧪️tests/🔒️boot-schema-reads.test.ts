import {afterEach,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import ts from "typescript";
import {codeSidecarScriptsV1,staticImportClosureV1} from "../../🛡️resilience/🧱️attestation-support/🟦️.ts";
import {sealEntriesV1} from "../../🛡️resilience/🟦️.ts";

const moduleRoot=resolve(dirname(fileURLToPath(import.meta.url)),"..","..");
const assetFolders=new Set(["🧬️schema","📖️texts"]);
const bootEntries:readonly string[]=Object.freeze([...sealEntriesV1,"🔁️replica/🟦️.ts","🔁️replica/🥾️entry/🟨️.mjs","🔁️replica/🧷️sidecars/🟦️.ts","🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs","🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs"]);
const scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});

/** 🔒️ One access into an imported JSON file that runs while the module loads: the reader, the JSON file and the text of the access. */
type EagerReadV1=Readonly<{reader:string;json:string;access:string}>;

const posix=(path:string):string=>path.split(sep).join("/");
const ownerOf=(json:string):string=>{const folder=dirname(json);return assetFolders.has(folder.split("/").pop()!)?dirname(folder):folder;};
const kindOf=(path:string):ts.ScriptKind=>path.endsWith(".ts")?ts.ScriptKind.TS:ts.ScriptKind.JS;

/** 🔒️ Every access `binding.…` into an imported JSON file that is evaluated at import time in `text` (`path` relative to `root`): function and method bodies, parameter defaults, instance members and type positions run later or never, so they are skipped; a reader inside the folder that owns the JSON file is not a cross-module read. */
export function eagerCrossModuleReadsV1(path:string,text:string):EagerReadV1[]{
 const source=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true,kindOf(path)),bindings=new Map<string,string>(),found:EagerReadV1[]=[];
 for(const statement of source.statements){
  if(!ts.isImportDeclaration(statement)||!ts.isStringLiteral(statement.moduleSpecifier)||!statement.moduleSpecifier.text.endsWith(".json")||!statement.moduleSpecifier.text.startsWith("."))continue;
  const clause=statement.importClause,json=posix(join(dirname(path),statement.moduleSpecifier.text));
  if(clause?.name!==undefined)bindings.set(clause.name.text,json);
  const named=clause?.namedBindings;
  if(named!==undefined&&ts.isNamespaceImport(named))bindings.set(named.name.text,json);
 }
 if(bindings.size===0)return found;
 const visit=(node:ts.Node):void=>{
  if(ts.isTypeNode(node)||ts.isImportDeclaration(node)||ts.isFunctionLike(node)&&!ts.isClassStaticBlockDeclaration(node))return;
  if(ts.isClassLike(node)){for(const member of node.members)if(ts.isClassStaticBlockDeclaration(member)||ts.isPropertyDeclaration(member)&&member.modifiers?.some(modifier=>modifier.kind===ts.SyntaxKind.StaticKeyword)===true)ts.forEachChild(member,visit);return;}
  if((ts.isPropertyAccessExpression(node)||ts.isElementAccessExpression(node))&&!ts.isPropertyAccessExpression(node.parent)&&!ts.isElementAccessExpression(node.parent)||ts.isPropertyAccessExpression(node)&&!(ts.isPropertyAccessExpression(node.parent)&&node.parent.expression===node)&&!(ts.isElementAccessExpression(node.parent)&&node.parent.expression===node)){
   let root:ts.Expression=node;while(ts.isPropertyAccessExpression(root)||ts.isElementAccessExpression(root))root=root.expression;
   if(ts.isIdentifier(root)&&bindings.has(root.text)){const json=bindings.get(root.text)!;if(!posix(path).startsWith(`${ownerOf(json)}/`)&&!json.startsWith(`${dirname(posix(path))}/`))found.push({reader:posix(path),json,access:node.getText(source)});return;}
  }
  ts.forEachChild(node,visit);
 };
 ts.forEachChild(source,visit);
 return found;
}

const closureOf=async(root:string,entries:readonly string[]):Promise<string[]>=>(await staticImportClosureV1(root,entries)).filter(path=>!path.startsWith("..")&&/\.(?:ts|mjs|js)$/u.test(path)&&!path.includes("/🧪️tests/"));
const readsOf=(root:string,files:readonly string[]):EagerReadV1[]=>files.flatMap(path=>eagerCrossModuleReadsV1(path,readFileSync(join(root,...path.split("/")),"utf8")));

const outsideReads=async(root:string,entries:readonly string[]):Promise<EagerReadV1[]>=>{
 const closure=await staticImportClosureV1(root,entries),outside=closure.filter(path=>path.startsWith("..")&&/\.(?:ts|mjs|js)$/u.test(path));
 return outside.flatMap(path=>eagerCrossModuleReadsV1(path,readFileSync(resolve(root,...path.split("/")),"utf8")));
};

/** 🔒️ The law of a lagging replica: it can hold new code next to an old schema file, so a module of its boot import closure that reads a JSON file of another module while it loads throws at the first import and the replica crash-loops, unable to ever receive the schema it lacks. The policy has to travel with the code as a constant (tested equal to the schema) and a live check has to be a pure, never-throwing function with a schema-owned refusal.
 * @see ../✂️live-cut/🟦️.ts `REPLICA_CUT_POLICY_V1` and `replicaCutRefusalV1` */
test("no module of the replica boot import closure reads a JSON file of another module while it loads",async()=>{
 const entries=[...bootEntries,...await codeSidecarScriptsV1(moduleRoot)],closure=await closureOf(moduleRoot,entries);
 expect(closure.length).toBeGreaterThan(50);
 for(const known of ["🔁️replica/🟦️.ts","🔁️replica/✂️live-cut/🟦️.ts","🔁️replica/🏮️status/🟦️.ts","🔁️replica/🧷️sidecars/🟦️.ts","🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs"])expect(closure,known).toContain(known);
 const found=[...readsOf(moduleRoot,closure),...await outsideReads(moduleRoot,entries)];
 expect(found.map(read=>`${read.reader} reads ${read.access} of ${read.json}`)).toEqual([]);
});

test("the walk finds an eager cross-module read and leaves lazy, own, type and instance positions alone",()=>{
 const flagged=(path:string,text:string):string[]=>eagerCrossModuleReadsV1(path,text).map(read=>read.access);
 const head=`import schema from "../📚️other/🧬️schema/🔣️.json" with {type:"json"};\nimport own from "./🧬️schema/🔣️.json" with {type:"json"};\nimport texts from "../📖️texts/🔣️.json" with {type:"json"};\n`;
 const reader="a/🛟️module/🟦️.ts";
 expect(flagged(reader,`${head}export const P=schema.definitions.P.const;`)).toEqual(["schema.definitions.P.const"]);
 expect(flagged(reader,`${head}export const P=Object.freeze(schema.definitions.P.const);`)).toEqual(["schema.definitions.P.const"]);
 expect(flagged(reader,`${head}const {a,b}=schema.definitions.P.const;`)).toEqual(["schema.definitions.P.const"]);
 expect(flagged(reader,`${head}export const P=schema["definitions"].P;`)).toEqual(['schema["definitions"].P']);
 expect(flagged(reader,`${head}export const named=new Map([["x",schema.definitions.P.const]]);`)).toEqual(["schema.definitions.P.const"]);
 expect(flagged(reader,`${head}class C{static policy=schema.definitions.P.const;}`)).toEqual(["schema.definitions.P.const"]);
 expect(flagged(reader,`${head}export const f=()=>schema.definitions.P.const;`)).toEqual([]);
 expect(flagged(reader,`${head}export function f(rule=schema.definitions.P.const){return schema.definitions.Q.const;}`)).toEqual([]);
 expect(flagged(reader,`${head}class C{rule=schema.definitions.P.const;read(){return schema.definitions.Q.const;}}`)).toEqual([]);
 expect(flagged(reader,`${head}export type T=typeof schema.definitions.P.const;`)).toEqual([]);
 expect(flagged(reader,`${head}export const P=own.definitions.P.const;`)).toEqual([]);
 expect(flagged("a/🧬️schema/🟦️.ts",`import schema from "./🔣️.json" with {type:"json"};\nexport const P=schema.definitions.P.const;`)).toEqual([]);
 expect(flagged("a/🛟️module/🟨️.mjs",`import schema from "../📚️other/🧬️schema/🔣️.json" with {type:"json"};\nexport const P=schema.definitions.P.const;`)).toEqual(["schema.definitions.P.const"]);
 expect(flagged(reader,`${head}export const P=texts;`)).toEqual([]);
});

test("the law fails on a new eager cross-module read that a boot entry reaches, also through a re-export",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-boot-reads-"));scratch.push(root);
 const put=(path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
 put("lib/🧬️schema/🔣️.json",`{"definitions":{}}`);
 put("boot/🟦️.ts",`export * from "../mid/🟦️.ts";\n`);
 put("mid/🟦️.ts",`import schema from "../lib/🧬️schema/🔣️.json" with {type:"json"};\nexport const P=schema.definitions.P.const;\n`);
 put("mid/🧪️tests/🟦️.ts",`import schema from "../../lib/🧬️schema/🔣️.json";\nexport const T=schema.definitions.T.const;\n`);
 put("other/🟦️.ts",`import schema from "../lib/🧬️schema/🔣️.json" with {type:"json"};\nexport const P=schema.definitions.P.const;\n`);
 const closure=await closureOf(root,["boot/🟦️.ts"]);
 expect(closure).toEqual(["boot/🟦️.ts","mid/🟦️.ts"]);
 expect(readsOf(root,closure).map(read=>read.reader)).toEqual(["mid/🟦️.ts"]);
 put("mid/🟦️.ts",`export const P={};\n`);
 expect(readsOf(root,await closureOf(root,["boot/🟦️.ts"]))).toEqual([]);
 expect(relative(root,join(root,"other"))).toBe("other");
});
