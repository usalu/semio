import{importedBindingsV1}from"../🔌️adapters/🟦️.ts";
/** 🧪️ The guard over the fixtures, with the schema checked by Ajv, the TypeScript sources read a second time by Bun and the Rust sources by tree-sitter. */
import{describe,expect,test}from"bun:test";
import Ajv from "ajv";
import{dirname,join}from"node:path";
import Parser from "web-tree-sitter";
import schema from "../🧬️schema/🔣️.json";
import policy from "../🔣️.json";
import fixture from "../🧫️fixtures/🔣️.json";
import references from "../🧫️fixtures/🦀️references.json";
import{compileIgnoreV1,sharedV1}from"../../🚧️boundary/🟦️.ts";
import{readFileSync}from"node:fs";
import{completionRefusalV1,holderOfV1,messageV1,missingHalvesV1,placementRefusalV1,stopsBuildsV1,tugOfWarV1,fewServingV1,importedTwiceV1,ringV1,unconfirmedReportV1,newFoldersV1,rustReferencesV1,type AlarmV1,type MissingV1,type TreeViewV1}from"../🟦️.ts";
import{typescriptFactsV1 as facts}from"../🔌️adapters/🟦️.ts";

const viewOf=(files:Record<string,string>):TreeViewV1=>({text:path=>files[path]});
const valid=(name:string,value:unknown)=>{const ajv=new Ajv({strict:false});ajv.addSchema(schema);return ajv.validate(`semio:shared-worktree:missing-half:v1#/definitions/${name}`,value);};

await Parser.init();
const rustParser=new Parser();
rustParser.setLanguage(await Parser.Language.load(join(dirname(Bun.resolveSync("tree-sitter-wasms/package.json",import.meta.dir)),"out/tree-sitter-rust.wasm")));
const escapedOf=(text:string):string=>text[1]==="u"?String.fromCodePoint(Number.parseInt(text.slice(3,-1),16)):text[1]==="x"?String.fromCharCode(Number.parseInt(text.slice(2),16)):text[1]==="\n"?"":text.slice(1);
const literalOf=(node:Parser.SyntaxNode):string=>{
 const open=node.text.indexOf('"')+1;
 if(node.type==="raw_string_literal")return node.text.slice(open,node.text.lastIndexOf('"'));
 let value="",at=open;
 for(const child of node.namedChildren.filter(child=>child.type==="escape_sequence")){const from=child.startIndex-node.startIndex;value+=node.text.slice(at,from)+escapedOf(child.text);at=from+child.text.length;}
 return value+node.text.slice(at,-1);
};
const isLiteral=(node:Parser.SyntaxNode|undefined):node is Parser.SyntaxNode=>node?.type==="string_literal"||node?.type==="raw_string_literal";
/** 🌳️ The same references as read by a real Rust parser. */
function parsedRustReferences(text:string):string[]{
 const root=rustParser.parse(text).rootNode,included:string[]=[],modules:string[]=[];
 for(const macro of root.descendantsOfType("macro_invocation")){
  const body=macro.namedChildren.find(child=>child.type==="token_tree"),parts=body?.namedChildren.filter(child=>!child.type.endsWith("comment"))??[];
  if(/^include(?:_str|_bytes)?$/u.test(macro.childForFieldName("macro")?.text??"")&&parts.length===1&&isLiteral(parts[0]))included.push(literalOf(parts[0]));
 }
 for(const module of root.descendantsOfType("mod_item")){
  let around=module.parent;
  while(around&&around.type!=="mod_item")around=around.parent;
  if(module.childForFieldName("body")||around)continue;
  for(let before=module.previousNamedSibling;before&&(before.type==="attribute_item"||before.type.endsWith("comment"));before=before.previousNamedSibling){
   const attribute=before.namedChildren.find(child=>child.type==="attribute");
   if(attribute?.namedChildren[0]?.text==="path"&&isLiteral(attribute.childForFieldName("value")??undefined))modules.push(literalOf(attribute.childForFieldName("value")!));
  }
 }
 return[...included,...modules];
}

describe("missing half",()=>{
 test("policy and fixture match the schema",()=>{expect(valid("Policy",policy)).toBe(true);expect(valid("Fixture",fixture)).toBe(true);});
 for(const row of fixture.cases)test(row.name,()=>{
  const view=viewOf(row.files as unknown as Record<string,string>),found=missingHalvesV1(row.changed,view,facts).filter(found=>sharedV1(found.path,false,ignore));
  expect(found).toEqual(row.expected as MissingV1[]);
  if(found[0])expect(holderOfV1(found[0],row.candidates,view,facts)?.origin??null).toBe(row.holder);
 });
 test("the value exports of every fixture source agree with Bun",()=>{
  const transpiler=new Bun.Transpiler({loader:"ts"});
  for(const row of fixture.cases)for(const[path,text]of Object.entries(row.files as unknown as Record<string,string>))if(path.endsWith(".ts")){
   const mine=new Set(facts.exports(path,text).names);
   for(const name of transpiler.scan(text).exports)expect(mine.has(name)).toBe(true);
  }
 });
 test("the Rust references of every fixture source agree with tree-sitter",()=>{
  let read=0;
  for(const row of fixture.cases)for(const[path,text]of Object.entries(row.files as unknown as Record<string,string>))if(path.endsWith(".rs")){
   expect([row.name,rustReferencesV1(text).sort()]).toEqual([row.name,parsedRustReferences(text).sort()]);read++;
  }
  expect(read).toBeGreaterThan(4);
 });
 const decoded=(name:string):string=>[...name].every(char=>char.codePointAt(0)!<256)?Buffer.from(name,"latin1").toString("utf8"):name;
 test("every relative import that Bun finds in a fixture source is one the parser finds, and none more in a source without any",()=>{
  const transpiler=new Bun.Transpiler({loader:"ts"}),relative=(names:string[])=>names.filter(name=>name.startsWith(".")).sort();
  for(const row of fixture.cases)for(const[path,text]of Object.entries(row.files as unknown as Record<string,string>))if(path.endsWith(".ts")){
   const mine=relative(facts.imports(path,text).map(entry=>entry.specifier)),theirs=relative(transpiler.scanImports(text).map(entry=>decoded(entry.path)));
   for(const name of theirs)expect(mine).toContain(name);
   if(row.name.startsWith("TypeScript strings"))expect([mine,theirs]).toEqual([[],[]]);
  }
 });
 const ignore=compileIgnoreV1(readFileSync(join(import.meta.dir,"../../../../../../../.gitignore"),"utf8"));
 test("every output that each machine builds itself is excluded by the repository's ignore rules, and a source never is",()=>{
  const built=["a/🤖️generated/x.ts","a/🤖️generated.rs","a/🕸️bindings/x.js","a/pkg/x.js","a/dist/x.js","a/🟨️boot.js","a/🟦️.js","a/⚛️x.js","a/📜️script.js","a/x.wasm","a/x_component.d.ts","🧰️framework/🔨️modules/🖱️ui/🎨️styling/🔤️tokens/🦀️.rs"],sources=["a/🟦️.ts","a/🦀️.rs","a/🔣️.json","a/package.json","a/distance/x.ts"];
  expect([...built,...sources].filter(path=>!sharedV1(path,false,ignore))).toEqual(built);
 });
 test("the reference vectors match the schema and the Python scanner",()=>{
  expect(valid("ReferenceFixture",references)).toBe(true);
  expect(Bun.spawnSync(["python3",`${import.meta.dir}/🦀️oracle.py`]).exitCode).toBe(0);
 });
 test("the reference vectors agree with tree-sitter",()=>{for(const row of references.cases)expect([row.name,rustReferencesV1(row.text).sort()]).toEqual([row.name,parsedRustReferences(row.text).sort()]);});
 test("a new module named beside an inline one belongs to the source that names it",()=>{
  const files:Record<string,string>={"a/🦀️.rs":'#[path = "part.rs"]\nmod part;\npub mod testkit { pub use super::part::x; }\n'};
  expect(missingHalvesV1(["a/🦀️.rs"],viewOf(files),facts).map(row=>[row.kind,row.path,row.importer])).toEqual([["missing-file","a/part.rs","a/🦀️.rs"]]);
 });
 for(const row of references.cases)test(row.name,()=>{expect([...rustReferencesV1(row.text)].sort()).toEqual([...row.references].sort());});
 test("placement refuses a moved live file, foreign bytes, a file that adds nothing and one that removes exports",()=>{
  const row=fixture.cases[2]!,view=viewOf(row.files as unknown as Record<string,string>),missing=row.expected[0] as MissingV1,good=row.candidates[1]!.text;
  const base={missing,baseSha:"a",liveSha:"a",stagedSha:"b",authorSha:"b",staged:good};
  expect(placementRefusalV1(base,view,facts)).toBe(null);
  expect(placementRefusalV1({...base,liveSha:"c"},view,facts)).toBe("live-moved");
  expect(placementRefusalV1({...base,authorSha:"c"},view,facts)).toBe("not-authors");
  expect(completionRefusalV1(missing,view.text(missing.path),row.candidates[0]!.text,view,facts)).toBe("does-not-add");
  expect(completionRefusalV1(missing,view.text(missing.path),row.candidates[2]!.text,view,facts)).toBe("removes-names");
 });
 test("only a finding that can stop builds is loud",()=>{
  expect(stopsBuildsV1({kind:"missing-file",path:"a/appends.json",names:[],importer:"a/🧪️tests/x/🦀️.rs"})).toBe(false);
  expect(stopsBuildsV1({kind:"missing-export",path:"a/🟦️.ts",names:["f"],importer:"📜️script.ts"})).toBe(true);
  expect(stopsBuildsV1({kind:"missing-file",path:"a/core/Cargo.toml",names:[],importer:"a/Cargo.toml"})).toBe(true);
 });
 test("a tug of war names both machines and the lines that come back: the 19:07 manifest",()=>{
  const without="members = [\n  \"a\",\n]\n",with_="members = [\n  \"a\",\n  \"tests/companion\",\n]\n",texts:Record<string,string>={e:with_,b:without};
  const history=[["g1-m02","1","b"],["g1-m21","2","e"],["g1-m02","3","b"],["g1-m21","4","e"]].map(([origin,hlc,sha256])=>({origin:origin!,hlc:hlc!,sha256:sha256!}));
  const tug=tugOfWarV1("w/Cargo.toml",history,sha=>texts[sha]);
  expect([tug?.back,tug?.other,tug?.times,tug?.lines]).toEqual(["g1-m21","g1-m02",2,['"tests/companion",']]);
  expect(tugOfWarV1("w/Cargo.toml",history.slice(0,2),sha=>texts[sha])).toBeUndefined();
 });
 test("a name imported twice and a fleet that stops serving: the 19:36 stop",()=>{
  expect(importedTwiceV1(importedBindingsV1("a.ts",'import{a,readProcessStartV1}from"./x";\nimport{readProcessStartV1}from"./y";\n'))).toEqual(["readProcessStartV1"]);
  expect(importedTwiceV1(importedBindingsV1("a.ts",'import{a as b,a}from"./x";'))).toEqual([]);
  const rows=[true,false,false].map((serves,index)=>({origin:`m${index}`,serves,reason:"",updatedMs:1000})),policy={servingQuietMs:100,servingStaleMs:10_000};
  const first=fewServingV1(rows,0,1000,policy);
  expect([first.alarm,fewServingV1(rows,first.sinceMs,1100,policy).alarm,fewServingV1(rows.slice(0,1),first.sinceMs,1100,policy).sinceMs]).toEqual([false,true,0]);
 });
 test("alarms ring at once, again while unconfirmed, and are forgotten when gone",async()=>{
  const fixture=await Bun.file(new URL("../🧫️fixtures/🚨️alarms.json",import.meta.url)).json();
  let ledger:Record<string,AlarmV1>={};
  for(const step of fixture.steps){
   const result=ringV1(ledger,step.holding.map((key:string)=>({key,line:{en:key,de:key}})),new Set(step.confirmed),step.now,fixture.repeatMs);
   ledger=result.ledger;
   expect([step.name,result.ring.map(alarm=>[alarm.key,alarm.rings])]).toEqual([step.name,step.ring]);
  }
 });
 test("confirmed unfinished work rings once an hour",()=>{
  const holding=[{key:"a",line:{en:"a",de:"a"},unfinished:true}],first=ringV1({},holding,new Set(),0,10,100),quiet=ringV1(first.ledger,holding,new Set(["a"]),99,10,100);
  expect([quiet.ring.length,ringV1(quiet.ledger,holding,new Set(["a"]),100,10,100).ring.length]).toEqual([0,1]);
 });
 test("an acknowledged alarm stays silent when a restarted watch sees it again",()=>{
  expect(ringV1({},[{key:"a",line:{en:"a",de:"a"}}],new Set(["a"]),0,10).ring).toEqual([]);
 });
 test("the unconfirmed report lists open alarms oldest first in both languages and no confirmed one",()=>{
  const alarm=(key:string,raisedMs:number,confirmedMs?:number)=>({key,line:{en:`en ${key}`,de:`de ${key}`},raisedMs,rangMs:raisedMs,rings:1,confirmedMs});
  const text=unconfirmedReportV1({b:alarm("b",2000),c:alarm("c",0,1),a:alarm("a",1000)});
  expect(text).toBe("# Unconfirmed alarms / Unbestätigte Alarme\n\n- `a` 1970-01-01T00:00:01.000Z\n  - en a\n  - de a\n- `b` 1970-01-01T00:00:02.000Z\n  - en b\n  - de b\n");
 });
 test("a new folder that nobody published is found after the quiet time",async()=>{
  const{folders}=await Bun.file(new URL("../🧫️fixtures/🚨️alarms.json",import.meta.url)).json();
  const step=newFoldersV1(folders.listed,path=>folders.live.includes(path)||folders.journaled.includes(path),folders.seen,folders.now,folders.quietMs);
  expect([step.mature,Object.keys(step.waiting).sort()]).toEqual([folders.mature,folders.waiting]);
 });
 test("messages fill both languages",()=>{const text=messageV1("missing-file",{importer:"a",path:"b"});expect(text.en).toContain("a names b");expect(text.de).toContain("a nennt b");});
});
