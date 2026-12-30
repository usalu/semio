"""🥒️ Builds `case-files-without-adapter-run-stage` on top of `empty-runs-are-red-stage`: a TypeScript file beside a feature that imports a test runner and exports no adapter runs as the plain test file it is, a feature nothing answers is refused with that reason, and a law holds every case folder of the checkout to one of the two. Usage: python3 -I case-files-stage.py <orphans.json>, where the argument lists the case folders nothing answers today."""
import hashlib,json,os,shutil,sys
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='case-files-without-adapter-run-stage';S=H+ID+'/';UNDER=H+'empty-runs-are-red-stage/tree/'
T='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/'
CORE=T+'🟦️.ts';TEXTS=T+'📖️texts/🔣️.json';LAW=T+'🧪️tests/🥒️case-answers/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
def put(path,text):
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
def write(path,*swaps):
    source=(UNDER if os.path.exists(UNDER+path) else R)+path;raw=open(source,'rb').read();digest=hashlib.sha256(raw).hexdigest();bases[path]=digest;open(S+'base/'+digest,'wb').write(raw);text=raw.decode()
    for old,new in swaps:
        assert text.count(old)==1,(path,text.count(old),old);text=text.replace(old,new)
    put(path,text)
def new(path,text):
    assert not os.path.exists(R+path);bases[path]=None;put(path,text)
write(CORE,
 ('import {testOwnerProjectName,discoverExactTestCase} from "../../../🧪️test/🧭️case-discovery/🟦️.ts";\n','import {testOwnerProjectName,discoverExactTestCase} from "../../../🧪️test/🧭️case-discovery/🟦️.ts";\nimport {ADAPTER_ENTRY_POINTS} from "../../../🧪️test/🗃️oracle-registry/🟦️.ts";\n'),
 ('''/** 🥒️ Maps an authored feature or a contributing adapter to the exact case its owner executes. */
export function testFileCaseV1''','''/** 🥒️ Whether the TypeScript file beside a feature is a test file of its own: it imports a test runner and exports no adapter the case host could load, so it runs as the plain test file it is. */
export function testFileStandsAloneV1(source:string,rules:TestFilePolicyV1=toolPolicy):boolean{return !ADAPTER_ENTRY_POINTS.typescript.pattern.test(source)&&testFileFactsV1(source,"nobody",undefined,rules).imported!=="none";}

/** 🥒️ Maps an authored feature or a contributing adapter to the exact case its owner executes; a TypeScript file that stands alone is no adapter. */
export function testFileCaseV1'''),
 ('return entry&&(entry.featurePath===file||Object.values(entry.adapters).includes(file))?entry:undefined;','''if(!entry||entry.featurePath!==file&&!Object.values(entry.adapters).includes(file))return;
 return file===entry.adapters.typescript&&testFileStandsAloneV1(readFileSync(resolve(root,file),"utf8"),rules)?undefined:entry;'''),
 ('  if(entry){\n   if(!routes.some(route=>route.file===entry.featurePath)){\n','''  if(entry){
   if(!Object.entries(entry.adapters).some(([language,path])=>ADAPTER_ENTRY_POINTS[language as keyof typeof ADAPTER_ENTRY_POINTS].pattern.test(source(resolve(root,path!))??"")))throw refuseTestFileV1("invalid","case.unanswered",{feature:entry.featurePath});
   if(!routes.some(route=>route.file===entry.featurePath)){
'''))
write(TEXTS,('    "file.not-test": {\n','''    "case.unanswered": {
      "en": "No adapter answers the feature {feature}: nothing would run for it. Write `export default defineTestAdapter(…)` beside it, or run the plain test file of the folder by its own name",
      "de": "Kein Adapter beantwortet das Feature {feature}: dafür würde nichts laufen. Schreibe `export default defineTestAdapter(…)` daneben oder starte die einfache Testdatei des Ordners mit ihrem Namen"
    },
    "file.not-test": {
'''))
found=json.load(open(sys.argv[1],encoding='utf8'))
reasons=[('feature only','Only the feature was written: the folder holds no adapter and no test in any language.','Nur das Feature wurde geschrieben: Der Ordner hat keinen Adapter und keinen Test in irgendeiner Sprache.',lambda files:not files),
 ('script','A script with checks of its own: it exports no adapter and imports no test runner.','Ein Skript mit eigenen Prüfungen: Es exportiert keinen Adapter und importiert keinen Testläufer.',lambda files:any(name.endswith(('.ts','.py')) for name in files)),
 ('data only','The folder holds data only: what should answer the feature is not there.','Der Ordner hat nur Daten: Was das Feature beantworten soll, fehlt.',lambda files:True)]
exceptions={name:[] for name,*_ in reasons}
for row in found:exceptions[next(name for name,_,_,test in reasons if test(row['files']))].append(row['dir'])
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/';B=L+'📚️library/'
routes=[{"file":L+'📝️todos/🧪️tests/🔍️todo-scanning/🥒️.feature',"route":"case"},
 {"file":B+'⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/⏳️busy-funding/🟦️.ts',"route":"suite"},
 {"file":B+'⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/⏳️busy-funding/🥒️.feature',"route":"case.unanswered"},
 {"file":'🧰️framework/🔨️modules/🧾️app-channel/🧪️tests/📦️archive-copy/🟦️.ts',"route":"plain"},
 {"file":'🧰️framework/🔨️modules/🧾️app-channel/🧪️tests/📦️archive-copy/🥒️.feature',"route":"case.unanswered"}]
new(LAW+'🔣️.json',json.dumps({"description":{"en":"Every case folder has an adapter that answers its feature or a file that runs as a plain test. The exceptions are the folders that have neither today, each group with its reason; an exception that is no longer needed is red too.","de":"Jeder Fallordner hat einen Adapter, der sein Feature beantwortet, oder eine Datei, die als einfacher Test läuft. Die Ausnahmen sind die Ordner, die heute beides nicht haben, jede Gruppe mit ihrem Grund; eine nicht mehr nötige Ausnahme ist ebenfalls rot."},
 "exceptions":[{"reason":{"en":en,"de":de},"cases":sorted(exceptions[name])} for name,en,de,_ in reasons if exceptions[name]],"routes":routes},ensure_ascii=False,indent=2)+'\n')
new(LAW+'🐍️.py','''"""🔮️ Independent reading of the case law: of the case folders given on standard input, which have neither an adapter entry point nor a plain test."""
import json,os,re,sys
ENTRY={'.ts':r'^export default defineTestAdapter\\(','.rs':r'^pub fn adapter\\(\\)\\s*->\\s*(?:\\w+::)*Adapter\\b','.go':r'^func Adapter\\(\\)\\s*\\*host\\.Adapter\\b','.py':r'^def adapter\\(\\)','.cs':r'\\bstatic\\s+Semio\\.Repo\\.Test\\.Adapter\\s+Create\\(\\)'}
RUNNER=r"""\\{[^}]*\\b(?:test|it|describe)\\b[^}]*\\}\\s*from\\s*["'](?:bun:test|vitest|[^"']*/🧪️(?:test|tests/🗿️artifact-rust)[^"']*)["']"""
PLAIN={'.ts':RUNNER,'.tsx':RUNNER,'.mts':RUNNER,'.js':RUNNER,'.mjs':RUNNER,'.go':r'^func Test\\w*\\(','.rs':r'#\\[(?:tokio::)?test\\]','.py':r'^\\s*def test_|unittest\\.TestCase|^import pytest'}
request=json.load(sys.stdin)
def held(path,table):
    pattern=table.get(os.path.splitext(path)[1])
    if pattern is None:return False
    with open(path,encoding='utf8') as file:return re.search(pattern,file.read(),re.M) is not None
orphans=[]
for case in request['cases']:
    folder=os.path.join(request['root'],case['directory'])
    if any(held(os.path.join(request['root'],path),ENTRY) for path in case['adapters']):continue
    if not any(held(os.path.join(folder,name),PLAIN) for name in os.listdir(folder) if os.path.isfile(os.path.join(folder,name))):orphans.append(case['directory'])
print(json.dumps(sorted(orphans)))
''')
new(LAW+'🟦️.ts','''/** 🥒️ Law: a case folder never holds tests that nobody runs. Either an adapter answers its feature, or a file of the folder runs as a plain test; a TypeScript file that imports a test runner and exports no adapter is such a file, and a feature that nothing answers is refused by name.
 * @see ../../🟦️.ts `testFileCaseV1` */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,readFileSync,readdirSync,statSync}from"node:fs";
import{dirname,join}from"node:path";
import{testPythonV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{discoverTestCases}from"../../../../../🧪️test/🧭️case-discovery/🟦️.ts";
import{ADAPTER_ENTRY_POINTS}from"../../../../../🧪️test/🗃️oracle-registry/🟦️.ts";
import{testFileFactsV1}from"../../🧭️runner/🟦️.ts";
import{readTestFilePolicyV1,readTestFileTablesV1,routeTestFilesEachV1}from"../../🟦️.ts";
import law from"./🔣️.json"with{type:"json"};

const root=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const NATIVE:readonly (readonly [string,RegExp])[]=[[".go",/^func Test\\w*\\(/m],[".rs",/#\\[(?:tokio::)?test\\]/],[".py",/^\\s*def test_|unittest\\.TestCase|^import pytest/m]];

test("every case folder of the checkout has an adapter that answers its feature or a plain test, but for the listed exceptions, agreeing with an independent Python reading",()=>{
 const rules=readTestFilePolicyV1(),cases=discoverTestCases(root),text=(path:string)=>readFileSync(join(root,path),"utf8");
 const orphans=cases.filter(row=>!Object.entries(row.adapters).some(([language,path])=>ADAPTER_ENTRY_POINTS[language as keyof typeof ADAPTER_ENTRY_POINTS].pattern.test(text(path!)))&&!readdirSync(join(root,row.caseDir)).some(name=>{
  const path=row.caseDir+"/"+name;if(!statSync(join(root,path)).isFile())return false;
  if(/\\.(?:ts|tsx|mts|js|mjs)$/u.test(name))return testFileFactsV1(text(path),"nobody",undefined,rules).imported!=="none";
  return NATIVE.some(([extension,pattern])=>name.endsWith(extension)&&pattern.test(text(path)));
 })).map(row=>row.caseDir).sort();
 expect(cases.length).toBeGreaterThan(1000);
 expect(orphans).toEqual(law.exceptions.flatMap(row=>row.cases).sort());
 const run=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify({root,cases:cases.map(row=>({directory:row.caseDir,adapters:Object.values(row.adapters)}))}),encoding:"utf8",maxBuffer:16*1024*1024});
 expect(run.status,run.stderr).toBe(0);expect(JSON.parse(run.stdout)).toEqual(orphans);
},600_000);

test("a file beside a feature that stands alone runs as a plain test or in its suite, an adapter runs its case, and a feature nothing answers is refused by name",()=>{
 const tables=readTestFileTablesV1(root);
 for(const row of law.routes){
  const routed=routeTestFilesEachV1(root,[row.file],tables);
  expect(routed.refusals.map(refusal=>(refusal.error as unknown as{key:string}).key.includes("case.unanswered")?"case.unanswered":String(refusal.error)).concat(routed.routes.map(route=>route.mode)),row.file).toEqual([row.route]);
 }
});
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"A file beside a feature that exports no adapter runs as the plain test it is, and a feature nothing answers is refused","after":["empty-runs-are-red-stage","capacity-neighbour-tests-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(bases),'files;',{name:len(rows) for name,rows in exceptions.items()})
