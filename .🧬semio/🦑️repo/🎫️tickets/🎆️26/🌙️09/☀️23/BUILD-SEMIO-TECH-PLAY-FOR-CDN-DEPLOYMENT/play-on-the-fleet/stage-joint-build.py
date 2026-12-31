"""🧺️ Writes `one-carried-job-describes-many-components-stage`: remote-exec's `a-carried-build-describes-its-component-stage` with everything it holds, and on top of it: several packages in one job, `--keep-going` for a build, finished descriptors back from a broken job. Run again when that stage or live changed; it stops when an expected text is not there exactly once."""
import hashlib, json, os, shutil, subprocess, sys

LIVE = "/Users/ueli/Documents/semio/"
HOME = os.path.expanduser("~/.local/share/semio/")
FIRST = HOME + "a-carried-build-describes-its-component-stage/"
NAME = "one-carried-job-describes-many-components-stage"
STAGE = HOME + NAME + "/"
O = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/"
C = O + "🧳️carried-source/"
A = C + "🧰️artifact-tool/"
new = {}
first = json.load(open(FIRST + "stage.json"))


def text(path):
    if path in new:
        return new[path]
    staged = FIRST + "tree/" + path
    return open(staged if os.path.exists(staged) else LIVE + path, encoding="utf8").read()


def edit(path, *pairs):
    held = text(path)
    for old, fresh in pairs:
        assert held.count(old) == 1, (path[-40:], held.count(old), old[:100])
        held = held.replace(old, fresh)
    new[path] = held


for path in first["bases"]:
    new[path] = text(path)
edit(C + "🟦️.ts", ('...values.action==="check"?["--keep-going"]:[]', '...values.action==="test"?[]:["--keep-going"]'))
edit(C + "🧪️tests/🐍️.py", ('if case["action"] == "check" else []', 'if case["action"] != "test" else []'))
edit(O + "👷️worker/🟦️.ts",
     ('wanted=named.action==="build"&&named.target!==undefined&&streams.exitCode===0,found=wanted&&tool!==undefined', 'wanted=named.action==="build"&&named.target!==undefined&&(streams.exitCode===0||tool!==undefined),found=wanted&&tool!==undefined'),
     ('if(wanted&&found.length===0)throw Error("the build reported no .wasm file of the named packages");\n       if(store===undefined)throw Error("no content store");\n       writeFileSync(carried.log', 'if(wanted&&streams.exitCode===0&&found.length===0)throw Error("the build left no file of the named packages");\n       if(store===undefined)throw Error("no content store");\n       writeFileSync(carried.log'),
     ("path:CARRIED_SOURCE_POLICY_V1.lane.log},...found],...store,signal});\n", "path:CARRIED_SOURCE_POLICY_V1.lane.log},...found],...store,signal});\n       if(streams.exitCode===0)tool?.demand();\n"))
edit(A + "🧬️schema/🔣️.json",
     ("The job builds the component, builds the tool natively from the same sent source, runs it in an empty folder and returns the files of the row under their plain names.", "The job builds every named component in one Cargo call, builds the tool natively from the same sent source, runs it for each component in an empty folder and returns the files of the row below the name of the package. A component that fails does not take the finished ones with it."),
     ("Der Auftrag baut die Komponente, baut das Werkzeug nativ aus derselben gesendeten Quelle, führt es in einem leeren Ordner aus und gibt die Dateien der Zeile unter ihren schlichten Namen zurück.", "Der Auftrag baut alle genannten Komponenten in einem Cargo-Aufruf, baut das Werkzeug nativ aus derselben gesendeten Quelle, führt es für jede Komponente in einem leeren Ordner aus und gibt die Dateien der Zeile unter dem Namen des Pakets zurück. Eine Komponente, die fehlschlägt, nimmt die fertigen nicht mit."),
     ('"required": ["words", "package", "target", "configuration"]', '"required": ["words", "packages", "target", "configuration"]'),
     ('''            "package": {"$ref": "#/definitions/Name"},
            "target": {"type": "string", "minLength": 1},''', '''            "packages": {"type": "array", "minItems": 1, "items": {"$ref": "#/definitions/Name"}},
            "target": {"type": "string", "minLength": 1},'''),
     ('''    "Report": {
      "type": "object", "additionalProperties": false, "required": ["version", "tool", "package"],
      "properties": {
        "version": {"const": 1},
        "tool": {"$ref": "#/definitions/Name"},
        "package"''', '''    "Failure": {
      "type": "object", "additionalProperties": false, "required": ["step", "exitCode", "en", "de"],
      "properties": {"step": {"$ref": "#/definitions/Step"}, "exitCode": {"type": "integer", "minimum": 1}, "en": {"type": "string", "minLength": 1}, "de": {"type": "string", "minLength": 1}}
    },
    "Component": {
      "type": "object", "additionalProperties": false, "required": ["package"],
      "properties": {
        "package"'''),
     ('"required": ["name", "sha256", "bytes"],\n          "properties": {"name"', '"required": ["name", "sha256", "bytes", "seconds"],\n          "description": "EN: The file the tool read; seconds is how long after the start of the build it was linked, 0 for one that is older. DE: Die Datei, die das Werkzeug las; seconds sagt, wie lange nach dem Beginn des Builds sie gelinkt wurde, 0 bei einer älteren.",\n          "properties": {"seconds": {"type": "integer", "minimum": 0}, "name"'),
     ('''        "failure": {
          "type": "object", "additionalProperties": false, "required": ["step", "exitCode", "en", "de"],
          "properties": {"step": {"$ref": "#/definitions/Step"}, "exitCode": {"type": "integer", "minimum": 1}, "en": {"type": "string", "minLength": 1}, "de": {"type": "string", "minLength": 1}}
        }
      }
    }
''', '''        "failure": {"$ref": "#/definitions/Failure"}
      }
    },
    "Report": {
      "type": "object", "additionalProperties": false, "required": ["version", "tool", "components"],
      "properties": {
        "version": {"const": 1},
        "tool": {"$ref": "#/definitions/Name"},
        "components": {"type": "array", "minItems": 1, "items": {"$ref": "#/definitions/Component"}},
        "failure": {"$ref": "#/definitions/Failure"}
      }
    }
'''),
     ('"packages": "{flag} needs exactly one package in --packages",', '"packages": "{flag} needs one to {maximum} different packages in --packages",\n      "components": "{count} of {total} components failed, the first is {package}: {detail}",'),
     ('"packages": "{flag} braucht genau ein Paket in --packages",', '"packages": "{flag} braucht ein bis {maximum} verschiedene Pakete in --packages",\n      "components": "{count} von {total} Komponenten schlugen fehl, die erste ist {package}: {detail}",'))
json.loads(new[A + "🧬️schema/🔣️.json"])

edit(A + "🟦️.ts",
     ('import{lstatSync,mkdirSync,readFileSync,readdirSync,rmSync}from"node:fs";', 'import{existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,rmSync}from"node:fs";'),
     ('import schema from"./🧬️schema/🔣️.json"with{type:"json"};', 'import operation from"../../🧬️schema/🔣️.json"with{type:"json"};\nimport schema from"./🧬️schema/🔣️.json"with{type:"json"};'),
     ("the worker's own `repo`, the sent tree, its work folder and the component build. */", "the worker's own `repo`, the sent tree, its work folder and the one build of all components. */"),
     ("words:readonly string[];package:string;target:string", "words:readonly string[];packages:readonly string[];target:string"),
     ('''/** 🧾️ What the runner leaves for the worker: the component it read, the digest the tool printed, or the step that failed. */
export type CarriedToolReportV1=Readonly<{version:1;tool:string;package:string;component?:Readonly<{name:string;sha256:string;bytes:number}>;digest?:string;failure?:Readonly<{step:CarriedToolStepV1;exitCode:number;en:string;de:string}>}>;
''', '''/** 🚧️ The step that failed, with the status of its command. */
export type CarriedToolFailureV1=Readonly<{step:CarriedToolStepV1;exitCode:number;en:string;de:string}>;
/** 🧩️ One component of a job: the file the tool read, the digest the tool printed, or the step that failed for it. */
export type CarriedToolComponentV1=Readonly<{package:string;component?:Readonly<{name:string;sha256:string;bytes:number;seconds:number}>;digest?:string;failure?:CarriedToolFailureV1}>;
/** 🧾️ What the runner leaves for the worker: every component and the step that failed for the whole job. */
export type CarriedToolReportV1=Readonly<{version:1;tool:string;components:readonly CarriedToolComponentV1[];failure?:CarriedToolFailureV1}>;
'''),
     ('export const carriedToolPathsV1=(work:string)=>({component:join(work,"component.wasm"),output:join(work,"output"),returned:join(work,"returned"),report:join(work,"report.json")});',
      'export const carriedToolPathsV1=(work:string)=>({components:join(work,"components"),component:(name:string)=>join(work,"components",`${name}.wasm`),output:join(work,"output"),returned:(name:string)=>join(work,"returned",name),report:join(work,"report.json")});'),
     ('/** 🔎️ The row of an id,', '/** 📏️ How many components one job may describe: their files and the log of the job fit into one answer. Pure. */\nexport const carriedToolMostPackagesV1=(tool:CarriedToolV1):number=>Math.floor((operation.policy.limits.maximumArtifactFiles-1)/tool.files.length);\n\n/** 🔎️ The row of an id,'),
     ('const id=values.artifactTool;\n if(id===undefined)return undefined;\n const tool=carriedToolV1(id),flag=CARRIED_TOOL_FLAG_V1,packages=values.packages;', 'const id=values.artifactTool;\n if(id===undefined)return undefined;\n const tool=carriedToolV1(id),flag=CARRIED_TOOL_FLAG_V1,names=typeof values.packages==="string"?values.packages.split(","):[],maximum=tool===undefined?0:carriedToolMostPackagesV1(tool);'),
     ('typeof packages!=="string"||packages.includes(",")?["packages",{flag}]', 'names.length===0||names.length>maximum||new Set(names).size!==names.length?["packages",{flag,maximum:String(maximum)}]'),
     ("the command line of the runner, and after it ended the returned files below `<package>/`, the report as result and the failed step on a fault. A stale record", "the command line of the runner, and after its process ended by itself, green or red, the files of every finished component below `<package>/`, a demand for those of all of them, the report as result and the failed step on a fault. A job that is cancelled or runs out of time returns nothing. A stale record"),
     ('paths=carriedToolPathsV1(work),name=String(input.values.packages);', 'paths=carriedToolPathsV1(work),packages=String(input.values.packages).split(",");'),
     ("component:{words:input.words,package:name,", "component:{words:input.words,packages,"),
     ('''   const problem=carriedToolFilesProblemV1(paths.returned,tool,"as");
   if(problem!==undefined)throw Error(carriedToolStepTextV1("tool-files",problem).en);
   return tool.files.map(file=>({source:join(paths.returned,file.as),path:`${name}/${file.as}`}));
''', '''   return packages.filter(name=>problem(name)===undefined).flatMap(name=>tool.files.map(file=>({source:join(paths.returned(name),file.as),path:`${name}/${file.as}`})));
  },
  demand():void{
   const bad=packages.filter(name=>problem(name)!==undefined);
   if(bad.length>0)throw Error(carriedToolTextV1("components",{count:bad.length,total:packages.length,package:bad[0]!,detail:carriedToolStepTextV1("tool-files",problem(bad[0]!)!).en}).en);
'''),
     (' return Object.freeze({\n  argv:', ' const problem=(name:string):BothV1|undefined=>existsSync(paths.returned(name))?carriedToolFilesProblemV1(paths.returned(name),tool,"as"):carriedToolTextV1("missing",{name:tool.files[0]!.as});\n return Object.freeze({\n  argv:'),
     ('''   const failure=read()?.failure;
   if(failure===undefined)return fault;
   const said=carriedToolStepTextV1(failure.step,failure);
''', '''   const record=read(),parts=record?.components.filter(row=>row.failure!==undefined)??[],failure=record?.failure??parts[0]?.failure;
   if(record===undefined||failure===undefined)return fault;
   const step=carriedToolStepTextV1(failure.step,failure),part=(language:"en"|"de")=>carriedToolTextV1("components",{count:parts.length,total:record.components.length,package:parts[0]!.package,detail:step[language]})[language],said=record.failure!==undefined?step:{en:part("en"),de:part("de")};
'''))

runner = text(A + "🏃️runner/🟦️.ts")
begin = runner.index("/** 🔗️ Runs one job with a tool")
end = runner.index("if(import.meta.main){")
new[A + "🏃️runner/🟦️.ts"] = runner[:begin] + '''type OpenV1<T>={-readonly[K in keyof T]:T[K]};

/** 🔗️ Runs one job with a tool: one build of all named components (its output passes through), a copy of the one `.wasm` of each out of the build lane, the native build of the tool from the same tree, then for each component the tool in an empty folder and its files moved to their plain names below the package. A failed source or tool build ends the job; a component that fails leaves the others alone. The record is written again after each component, so the work folder always tells what was finished. The exit status is that of the first failure, 0 without one.
 * @see ../🧪️tests/🟦️.test.ts */
export async function runCarriedToolV1(plan:CarriedToolPlanV1,io:Readonly<{signal:AbortSignal;out:(chunk:Buffer)=>void;err:(chunk:Buffer)=>void;start?:CarriedToolStartV1}>):Promise<number>{
 const tool=carriedToolV1(plan.tool)!,paths=carriedToolPathsV1(plan.work),start=io.start??CARRIED_TOOL_START_V1,{signal}=io;
 const components=plan.component.packages.map((name):OpenV1<CarriedToolComponentV1>=>({package:name})),record:OpenV1<CarriedToolReportV1>={version:1,tool:tool.id,components};
 let at:CarriedToolStepV1="source",code=0;
 const save=async():Promise<void>=>{await writeFile(`${paths.report}.new`,JSON.stringify(record));await rename(`${paths.report}.new`,paths.report);};
 const say=(step:CarriedToolStepV1,name=""):void=>{at=step;io.err(Buffer.from(`[carried tool] ${step}${name===""?"":` ${name}`}\\n`));};
 const run=async(step:CarriedToolStepV1,argv:readonly string[],cwd:string,name?:string,out?:(chunk:Buffer)=>void):Promise<Readonly<{code:number;text:string}>>=>{
  signal.throwIfAborted();say(step,name);
  const held:Buffer[]=[];
  const ended=await start(argv,{cwd,signal,out:chunk=>{held.push(chunk);out?.(chunk);},err:io.err});
  signal.throwIfAborted();
  return{code:ended,text:Buffer.concat(held).toString("utf8")};
 };
 const demand=(step:CarriedToolStepV1,ended:Readonly<{code:number;text:string}>):string=>{
  if(ended.code!==0)throw new StepFailureV1(step,carriedToolTextV1("exit",{code:ended.code}),ended.code);
  return ended.text;
 };
 const failure=(error:unknown,name=""):CarriedToolFailureV1=>{
  const plain=String((error as Error)?.message??error),failed=error instanceof StepFailureV1?error:new StepFailureV1(at,{en:plain,de:plain}),said=carriedToolStepTextV1(failed.step,failed.detail);
  io.err(Buffer.from(`[carried tool] ${name===""?"":`${name}: `}${said.en} / ${said.de}\\n`));
  return{step:failed.step,exitCode:failed.exitCode,...failed.detail};
 };
 const each=async(rows:readonly OpenV1<CarriedToolComponentV1>[],work:(row:OpenV1<CarriedToolComponentV1>)=>Promise<void>):Promise<void>=>{
  for(const row of rows){
   try{await work(row);}catch(error){signal.throwIfAborted();row.failure=failure(error,row.package);}
   await save();
  }
 };
 try{
  await mkdir(paths.components,{recursive:true});
  const manifest=join(plan.tree,tool.workspace,"Cargo.toml");
  if(!existsSync(manifest))throw new StepFailureV1("source",carriedToolTextV1("manifest",{path:tool.workspace==="."?"Cargo.toml":`${tool.workspace}/Cargo.toml`}));
  const began=Date.now(),built=await run("component-build",[plan.repo,...plan.component.words],process.cwd(),undefined,io.out);
  code=built.code;
  await each(components,async row=>{
   at="component-artifact";
   const found=cargoWasmArtifactsV1(built.text,[row.package],plan.component.target,plan.component.configuration);
   if(found.length===0)demand("component-build",built);
   if(found.length!==1)throw new StepFailureV1("component-artifact",carriedToolTextV1("artifacts",{package:row.package,count:found.length}));
   const facts=await stat(found[0]!.source);
   await copyFile(found[0]!.source,paths.component(row.package));
   row.component={name:basename(found[0]!.source),sha256:await hashOf(paths.component(row.package)),bytes:facts.size,seconds:Math.max(0,Math.round((facts.mtimeMs-began)/1000))};
  });
  const ready=components.filter(row=>row.component!==undefined);
  if(ready.length>0){
   const words=carriedCargoArgumentsV1({action:"build",configuration:tool.configuration,parallelism:tool.parallelism,packages:tool.package,workspace:[tool.workspace]},plan.tree);
   const program=carriedToolProgramV1(demand("tool-build",await run("tool-build",[plan.repo,...words,"--bin",tool.binary],process.cwd())),tool);
   if(program===undefined)throw new StepFailureV1("tool-build",carriedToolTextV1("binary",{binary:tool.binary}));
   await each(ready,async row=>{
    await rm(paths.output,{recursive:true,force:true});await mkdir(paths.output,{recursive:true});
    const digest=carriedToolDigestV1(demand("tool-run",await run("tool-run",[program,...carriedToolArgumentsV1(tool,paths.component(row.package),paths.output)],paths.output,row.package,io.out)),tool);
    if(digest!==undefined)row.digest=digest;
    at="tool-files";
    const problem=carriedToolFilesProblemV1(paths.output,tool,"name");
    if(problem!==undefined)throw new StepFailureV1("tool-files",problem);
    await mkdir(paths.returned(row.package),{recursive:true});
    for(const file of tool.files)await rename(join(paths.output,file.name),join(paths.returned(row.package),file.as));
   });
  }
  return components.find(row=>row.failure!==undefined)?.failure?.exitCode??code;
 }catch(error){
  if(signal.aborted)return 130;
  record.failure=failure(error);
  return record.failure.exitCode;
 }finally{
  await rm(paths.components,{recursive:true,force:true});
  await save();
 }
}

''' + runner[end:]
edit(A + "🏃️runner/🟦️.ts",
     (" constructor(readonly step:CarriedToolStepV1,readonly detail:Readonly<{en:string;de:string}>,readonly exitCode=1){super(detail.en);}\n", " readonly step:CarriedToolStepV1;readonly detail:Readonly<{en:string;de:string}>;readonly exitCode:number;\n constructor(step:CarriedToolStepV1,detail:Readonly<{en:string;de:string}>,exitCode=1){super(detail.en);this.step=step;this.detail=detail;this.exitCode=exitCode;}\n"),
     ("carriedToolV1,type CarriedToolPlanV1,", "carriedToolV1,type CarriedToolComponentV1,type CarriedToolFailureV1,type CarriedToolPlanV1,"))
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "stage-joint-build-tests.py"), encoding="utf8").read())

if os.path.exists(STAGE):
    shutil.rmtree(STAGE)
bases = {}
for path, held in new.items():
    target = STAGE + "tree/" + path
    os.makedirs(os.path.dirname(target), exist_ok=True)
    open(target, "w", encoding="utf8").write(held)
    bases[path] = hashlib.sha256(open(LIVE + path, "rb").read()).hexdigest() if os.path.exists(LIVE + path) else None
for model in (C + "🧪️tests/🐍️.py", A + "🧪️tests/🐍️.py"):
    vectors = os.path.dirname(model) + "/🔣️.json"
    os.makedirs(os.path.dirname(STAGE + "tree/" + vectors), exist_ok=True)
    needed = os.path.dirname(os.path.dirname(model)) + "/🧬️schema/🔣️.json"
    for extra in (needed, O + "🧬️schema/🔣️.json"):
        if not os.path.exists(STAGE + "tree/" + extra):
            os.makedirs(os.path.dirname(STAGE + "tree/" + extra), exist_ok=True)
            shutil.copyfile(LIVE + extra, STAGE + "tree/" + extra)
    subprocess.run([sys.executable, "-I", STAGE + "tree/" + model], check=True)
    subprocess.run([sys.executable, "-I", STAGE + "tree/" + model, "--check"], check=True)
    bases[vectors] = hashlib.sha256(open(LIVE + vectors, "rb").read()).hexdigest() if os.path.exists(LIVE + vectors) else None
for folder, _, names in os.walk(STAGE + "tree"):
    for name in names:
        path = os.path.relpath(os.path.join(folder, name), STAGE + "tree")
        if path not in bases:
            os.remove(os.path.join(folder, name))
manifest = {"version": 1, "id": NAME, "lane": "agent", "title": "One carried job builds and describes many components, and a broken job returns the descriptors it finished. Native inputs: none", "after": [], "bases": bases, "deletes": []}
json.dump(manifest, open(STAGE + "stage.json", "w", encoding="utf8"), ensure_ascii=False, indent=1)
print(len(bases), "files in", STAGE)
