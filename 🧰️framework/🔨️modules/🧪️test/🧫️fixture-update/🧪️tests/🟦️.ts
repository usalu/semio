/** 🧫️ Contract of the fixture update mode: the one switch, both modes of the helper on real files, the mismatch summary, the guard scan against its corpus, the independent Python oracle and the TypeScript compiler as third-party lexer, and the checkout itself holding no test that writes a tracked fixture outside the update mode.
 * @see ./🥒️.feature
 * @see ./🔣️.json
 */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import ts from "typescript";
import corpus from "./🔣️.json" with {type:"json"};
import {FIXTURE_GUARD_POLICY_V1,FIXTURE_UPDATE_SWITCH_V1,FixtureMismatchErrorV1,expectFixtureV1,fixtureFindingTextV1,fixtureGuardBlankV1,fixtureGuardScanV1,fixtureGuardTestSourceV1,fixtureGuardTreeV1,fixtureMismatchTextV1,fixtureMismatchV1,fixtureModeV1} from "../🟦️.ts";

const module=resolve(import.meta.dir,".."),root=resolve(module,"../../../..");
const scratch=():string=>mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fixture-update-"));
const update={[FIXTURE_UPDATE_SWITCH_V1.environment]:FIXTURE_UPDATE_SWITCH_V1.enabled};
const strip=(rows:readonly {path:string;line:number;kind:string;detail:string}[])=>rows.map(({line,kind,detail})=>({line,kind,detail}));

test("the one switch is SEMIO_FIXTURES_UPDATE=1 and every corpus value chooses its mode",()=>{
 expect(FIXTURE_UPDATE_SWITCH_V1).toEqual({environment:"SEMIO_FIXTURES_UPDATE",enabled:"1",excerptCharacters:160});
 for(const row of corpus.switches)expect(fixtureModeV1(row.environment as NodeJS.ProcessEnv),row.name).toBe(row.expect as "normal"|"update");
});

test("a normal run refuses a changed or missing fixture with the diff and writes nothing",()=>{
 const folder=scratch();
 try{
  const present=join(folder,"present.json"),missing=join(folder,"nested","missing.json");
  writeFileSync(present,"{\n  \"a\": 1\n}\n");
  expect(expectFixtureV1(present,"{\n  \"a\": 1\n}\n",{})).toBe("same");
  let refused:unknown;
  try{expectFixtureV1(present,"{\n  \"a\": 2\n}\n",{SEMIO_LANGUAGE:"en"});}catch(error){refused=error;}
  expect(refused).toBeInstanceOf(FixtureMismatchErrorV1);
  const mismatch=(refused as FixtureMismatchErrorV1).mismatch;
  expect([mismatch.path,mismatch.kind,mismatch.line,mismatch.expectedLine,mismatch.actualLine]).toEqual([present,"changed",2,"  \"a\": 1","  \"a\": 2"]);
  expect((refused as Error).message).toContain("would change");
  expect((refused as Error).message).toContain("SEMIO_FIXTURES_UPDATE=1");
  expect(readFileSync(present,"utf8")).toBe("{\n  \"a\": 1\n}\n");
  expect(()=>expectFixtureV1(missing,"x",{SEMIO_LANGUAGE:"de"})).toThrow("fehlt");
  expect(existsSync(join(folder,"nested"))).toBe(false);
 }finally{rmSync(folder,{recursive:true,force:true});}
});

test("the update mode writes only what differs, atomically, and leaves nothing staged",()=>{
 const folder=scratch();
 try{
  const present=join(folder,"present.bin"),missing=join(folder,"nested","missing.json");
  writeFileSync(present,"old\n");
  expect(expectFixtureV1(present,new TextEncoder().encode("new\n"),update)).toBe("written");
  expect(readFileSync(present,"utf8")).toBe("new\n");
  expect(expectFixtureV1(present,"new\n",update)).toBe("same");
  expect(expectFixtureV1(missing,"created\n",update)).toBe("written");
  expect(readFileSync(missing,"utf8")).toBe("created\n");
  expect(readdirSync(folder,{recursive:true,encoding:"utf8"}).filter(name=>name.endsWith(".fixture-update"))).toEqual([]);
 }finally{rmSync(folder,{recursive:true,force:true});}
});

test("the mismatch summaries of the corpus match and read in English, German or both",()=>{
 for(const row of corpus.mismatches)expect(fixtureMismatchV1(row.path,row.expected,row.actual),row.name).toEqual({path:row.path,...row.expect} as never);
 const mismatch=fixtureMismatchV1("a/🔣️.json","one\n","two\n");
 const english=fixtureMismatchTextV1(mismatch,["en"]),german=fixtureMismatchTextV1(mismatch,["de"]);
 for(const text of [english,german])for(const part of ["a/🔣️.json","\"one\"","\"two\"","SEMIO_FIXTURES_UPDATE=1"])expect(text).toContain(part);
 expect(german).toContain("würde sich ändern");
 expect(fixtureMismatchTextV1(mismatch,["en","de"])).toBe(`${english} / ${german}`);
});

test("the guard finds exactly the corpus findings and names them in both languages",()=>{
 for(const row of corpus.scans)expect(strip(fixtureGuardScanV1(row.path,row.text)),row.name).toEqual(row.expect as never);
 for(const row of corpus.tests)expect(fixtureGuardTestSourceV1(row.path),row.path).toBe(row.expect);
 const finding={path:"a/🧪️tests/x/🟦️.ts",line:3,kind:"write" as const,detail:"writeFileSync"};
 expect(fixtureFindingTextV1(finding,["en","de"])).toContain("a/🧪️tests/x/🟦️.ts:3");
 expect(fixtureFindingTextV1({...finding,kind:"switch",detail:"BIM_BLESS"},["de"])).toContain("privaten Aktualisierungsschalter BIM_BLESS");
});

test("the independent Python oracle reproduces the switch, the summaries, the guard and the test-source rule",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(module,"🔣️.json"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as {switches:string[];mismatches:unknown[];scans:{path:string;line:number;kind:string;detail:string}[][];tests:boolean[]};
 expect(oracle.switches).toEqual(corpus.switches.map(row=>fixtureModeV1(row.environment as NodeJS.ProcessEnv)));
 expect(oracle.mismatches).toEqual(corpus.mismatches.map(row=>fixtureMismatchV1(row.path,row.expected,row.actual)) as never);
 expect(oracle.scans).toEqual(corpus.scans.map(row=>fixtureGuardScanV1(row.path,row.text)) as never);
 expect(oracle.tests).toEqual(corpus.tests.map(row=>fixtureGuardTestSourceV1(row.path)));
});

test("the Python helper holds both modes on real files and summarizes the corpus mismatches",()=>{
 const folder=scratch();
 try{
  const script=`import importlib.util,json,sys
spec=importlib.util.spec_from_file_location("fixture_update",sys.argv[1]);helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
corpus=json.load(open(sys.argv[2],encoding="utf-8"));folder=sys.argv[3]
present=folder+"/present.json";open(present,"w").write("old\\n")
rows={"modes":[helper.mode(row["environment"]) for row in corpus["switches"]],"mismatches":[helper.mismatch(row["path"],None if row["expected"] is None else row["expected"].encode(),row["actual"].encode()) for row in corpus["mismatches"]]}
try:helper.expect_fixture(present,"new\\n",{"SEMIO_LANGUAGE":"de"});rows["normal"]="passed"
except helper.FixtureMismatch as error:rows["normal"]=[error.mismatch["kind"],error.mismatch["line"],"würde sich ändern" in str(error),open(present).read()]
rows["update"]=[helper.expect_fixture(present,"new\\n",{"SEMIO_FIXTURES_UPDATE":"1"}),helper.expect_fixture(present,"new\\n",{"SEMIO_FIXTURES_UPDATE":"1"}),open(present).read(),helper.expect_fixture(folder+"/n/m.json","x",{"SEMIO_FIXTURES_UPDATE":"1"})]
print(json.dumps(rows,ensure_ascii=False))`;
  const run=spawnSync("python3",["-I","-c",script,join(module,"🐍️.py"),join(import.meta.dir,"🔣️.json"),folder],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  const rows=JSON.parse(run.stdout);
  expect(rows.modes).toEqual(corpus.switches.map(row=>row.expect));
  expect(rows.mismatches).toEqual(corpus.mismatches.map(row=>({path:row.path,...row.expect})));
  expect(rows.normal).toEqual(["changed",1,true,"old\n"]);
  expect(rows.update).toEqual(["written","same","new\n","written"]);
 }finally{rmSync(folder,{recursive:true,force:true});}
});

const compilerMask=(text:string):string=>{
 const source=ts.createSourceFile("probe.ts",text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS),spans:[number,number][]=[];
 const comments=(ranges:readonly ts.CommentRange[]|undefined)=>{for(const range of ranges??[])spans.push([range.pos,range.end]);};
 const visit=(node:ts.Node):void=>{
  comments(ts.getLeadingCommentRanges(text,node.pos));comments(ts.getTrailingCommentRanges(text,node.end));
  if(ts.isStringLiteral(node)||ts.isNoSubstitutionTemplateLiteral(node)||ts.isTemplateExpression(node)||ts.isRegularExpressionLiteral(node)){spans.push([node.getStart(source),node.end]);return;}
  node.forEachChild(visit);
 };
 visit(source);comments(ts.getLeadingCommentRanges(text,source.endOfFileToken.pos));
 const out=text.split("");
 for(const [start,end] of spans)for(let index=start;index<end;index++)if(text[index]!=="\n")out[index]=" ";
 return out.join("");
};

test("the script lexer blanks exactly the literals and comments the TypeScript compiler finds",()=>{
 const texts=[readFileSync(join(module,"🟦️.ts"),"utf8"),readFileSync(join(import.meta.dir,"🟦️.ts"),"utf8"),...corpus.scans.filter(row=>row.path.endsWith(".ts")).map(row=>row.text)];
 for(const text of texts)expect(fixtureGuardBlankV1("script",text),text.slice(0,60)).toBe(compilerMask(text));
});

test("no test source of the checkout writes a tracked fixture or declares a private update switch",()=>{
 const findings=fixtureGuardTreeV1(root);
 expect(findings.map(finding=>fixtureFindingTextV1(finding,["en"]))).toEqual([]);
 expect(FIXTURE_GUARD_POLICY_V1.sanctioned.every(path=>existsSync(join(root,path)))).toBe(true);
},600_000);
