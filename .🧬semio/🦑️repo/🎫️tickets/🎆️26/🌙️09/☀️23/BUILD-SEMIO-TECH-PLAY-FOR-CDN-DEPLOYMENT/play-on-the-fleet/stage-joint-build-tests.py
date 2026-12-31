# 🧪️ The tests of `stage-joint-build.py`: the Python model of a job with several components and the TypeScript contract against it. Run by that script, not alone.
MODEL = A + "🧪️tests/🐍️.py"
held = text(MODEL)
head, rest = held.split("def order(case):", 1)
_, tail = rest.split("def file(row,", 1)
tail_head, _ = tail.split("jobs = [\n", 1)
new[MODEL] = (head + '''def outcome(case, part):
    """How one component ends: the step, the message with its name and the exit status, or None when it is finished."""
    wasm = part.get("wasm", 1)
    if wasm == 0 and case.get("build", 0):
        return ["component-build", "exit", None, case["build"]]
    if wasm != 1:
        return ["component-artifact", "artifacts", None, 1]
    if case.get("toolBuild", 0) or case.get("cancel") == part["package"]:
        return None
    if part.get("tool", 0):
        return ["tool-run", "exit", None, part["tool"]]
    problem = folder(part["files"])
    return ["tool-files", *problem, 1] if problem else None


def order(case):
    parts = case["components"]
    said = {"steps": [], "exitCode": 0, "failed": None, "key": None, "components": [{"package": part["package"], "failed": None, "key": None, "name": None, "returned": []} for part in parts]}
    if not case.get("manifest", True):
        return {**said, "exitCode": 1, "failed": "source", "key": "manifest"}
    said["steps"].append("component-build")
    ends = [outcome(case, part) for part in parts]
    ready = [index for index, part in enumerate(parts) if part.get("wasm", 1) == 1]
    reached = [index for index in range(len(parts)) if index not in ready]
    if ready:
        said["steps"].append("tool-build")
        if case.get("toolBuild", 0):
            said.update({"exitCode": case["toolBuild"], "failed": "tool-build", "key": "exit"})
        else:
            for index in ready:
                said["steps"].append("tool-run")
                if case.get("cancel") == parts[index]["package"]:
                    said["exitCode"] = 130
                    break
                reached.append(index)
                if ends[index] is None:
                    said["components"][index]["returned"] = [file["as"] for file in tool["files"]]
    for index in reached:
        if ends[index]:
            said["components"][index].update(dict(zip(("failed", "key", "name"), ends[index])))
    if not said["exitCode"]:
        said["exitCode"] = next((ends[index][3] for index in range(len(parts)) if ends[index]), case.get("build", 0))
    return said


def file(row,''' + tail_head + '''most = (json.loads((here.parents[2] / "🧬️schema" / "🔣️.json").read_text("utf8"))["policy"]["limits"]["maximumArtifactFiles"] - 1) // len(tool["files"])
refusals += [{**good, "packages": ",".join(f"semio-{index}" for index in range(count))} for count in (most, most + 1)] + [{**good, "packages": "semio-a,semio-b,semio-a"}]


def one(files, **more):
    return [{"package": "semio-a", "files": files, **more}]


def many(**changed):
    return [{"package": f"semio-{letter}", "files": whole, **changed.get(letter, {})} for letter in "abc"]


jobs = [
    {"name": "both files come back under their plain names", "components": one(whole)},
    {"name": "a file may be as large as its limit", "components": one([file(pack, pack["bytes"]), file(mirror)])},
    {"name": "a source without the workspace of the tool builds nothing", "manifest": False, "components": one(whole)},
    {"name": "the component does not build", "build": 101, "components": one(whole, wasm=0)},
    {"name": "the build yields no component", "components": one(whole, wasm=0)},
    {"name": "the build yields two components", "components": one(whole, wasm=2)},
    {"name": "the tool does not build", "toolBuild": 101, "components": one(whole)},
    {"name": "the tool refuses the component", "components": one(whole, tool=1)},
    {"name": "the tool refuses its arguments", "components": one([], tool=2)},
    {"name": "a file is missing", "components": one([file(pack)])},
    {"name": "a temporary file stays behind", "components": one([*whole, {"name": ".descriptor.pack-new.7", "bytes": 1, "kind": "file"}])},
    {"name": "a file the table does not name", "components": one([*whole, {"name": "actor.semio", "bytes": 1, "kind": "file"}])},
    {"name": "a link stands for a file", "components": one([file(pack, kind="link"), file(mirror)])},
    {"name": "a folder stands for a file", "components": one([file(pack), file(mirror, kind="folder")])},
    {"name": "a file is over its limit", "components": one([file(pack, pack["bytes"] + 1), file(mirror)])},
    {"name": "cancelled while the tool runs", "cancel": "semio-a", "components": one(whole)},
    {"name": "three components come back from one build", "components": many()},
    {"name": "one of three does not build, the others come back", "build": 101, "components": many(b={"wasm": 0})},
    {"name": "none of three builds", "build": 101, "components": many(a={"wasm": 0}, b={"wasm": 0}, c={"wasm": 0})},
    {"name": "every component is there, yet the build ended badly", "build": 101, "components": many()},
    {"name": "the tool refuses the first of three, the others come back", "components": many(a={"tool": 1})},
    {"name": "a file of the second is missing, the third comes back", "components": many(b={"files": [file(pack)]})},
    {"name": "cancelled at the second, the first is kept", "cancel": "semio-b", "components": many()},
    {"name": "the tool does not build for three", "toolBuild": 101, "components": many()},
]
''' + held[held.index("document = {\n"):]).replace('''    return None if isinstance(packages, str) and "," not in packages else "packages"''', '''    names = packages.split(",") if isinstance(packages, str) else []
    limits = json.loads((here.parents[2] / "🧬️schema" / "🔣️.json").read_text("utf8"))["policy"]["limits"]
    return None if names and len(set(names)) == len(names) and len(names) * len(row["files"]) < limits["maximumArtifactFiles"] else "packages"''')
new[MODEL] = new[MODEL].replace("which tool folder is taken and how far a job with a tool gets.", "how far a job with a tool gets and which components come back from it.")

TEST = A + "🧪️tests/🟦️.test.ts"
held = text(TEST)
top, rest = held.split("type Job=", 1)
_, middle = rest.split('test("the table is closed', 1)
table, after = middle.split('for(const job of vectors.jobs as Job[])', 1)
process_part = after[after.index('test("a process of this machine'):after.index('test("a worker starts the runner')]
worker_part = after[after.index('test("a worker starts the runner'):]
new[TEST] = top.replace("on exactly one component; the job builds the component, builds the tool from the same source, runs it in an empty folder and returns exactly the files of the row under their plain names, or names the step that failed.", "on as many components as fit into one answer; the job builds them in one Cargo call, builds the tool once from the same source, runs it for each in an empty folder and returns exactly the files of the row below the package, names every component that failed and keeps the finished ones.").replace("CARRIED_TOOLS_V1,carriedToolTextV1", "CARRIED_TOOLS_V1,carriedToolMostPackagesV1,carriedToolTextV1") + '''type Part={package:string;files:{name:string;bytes:number;kind:string}[];wasm?:number;tool?:number};
type Job={name:string;manifest?:boolean;build?:number;toolBuild?:number;cancel?:string;components:Part[];expected:{steps:string[];exitCode:number;failed:string|null;key:string|null;components:{package:string;failed:string|null;key:string|null;name:string|null;returned:string[]}[]}};
const jobs=vectors.jobs as unknown as Job[],tool=carriedToolV1("plugin-describe")!,digest="d".repeat(64),signal=new AbortController().signal;
const linked=(job:Job)=>job.components.some(part=>part.files.some(file=>file.kind==="link")),bytesOf=(name:string)=>`\\0asm ${name}`;

function cargo(root:string,plan:CarriedToolPlanV1,job:Job,stop:AbortController,seen:string[]):CarriedToolStartV1{
 return async(argv,at)=>{
  const said=(value:unknown)=>at.out(Buffer.from(`${JSON.stringify(value)}\\n`));
  if(argv[0]===plan.repo&&!argv.includes("--bin")){
   seen.push("component-build");
   expect(argv).toEqual([plan.repo,...plan.component.words]);
   for(const part of job.components)for(let index=0;index<(part.wasm??1);index++){const file=join(root,`${part.package.replaceAll("-","_")}_${index}.wasm`);writeFileSync(file,bytesOf(part.package));said({reason:"compiler-artifact",package_id:`path+file:///r/x#${part.package}@0.1.0`,filenames:[file]});}
   if(job.build)at.err(Buffer.from("error[E0432]: unresolved import\\n"));
   return job.build??0;
  }
  if(argv[0]===plan.repo){
   seen.push("tool-build");
   expect(argv).toContain("--locked");expect(argv).toContain("--parallelism=1");expect(argv).not.toContain("--target");
   expect(argv.slice(argv.indexOf("--manifest-path"))).toEqual(["--manifest-path",`${plan.tree}/Cargo.toml`,"-p",tool.package,"--bin",tool.binary]);
   said({reason:"compiler-artifact",target:{name:tool.binary},executable:join(root,"made-up-tool")});
   return job.toolBuild??0;
  }
  seen.push("tool-run");
  const part=job.components.find(row=>argv[2]===join(plan.work,"components",`${row.package}.wasm`))!;
  expect(argv).toEqual([join(root,"made-up-tool"),"describe",join(plan.work,"components",`${part.package}.wasm`),"--out",at.cwd]);
  expect(readdirSync(at.cwd)).toEqual([]);expect(readFileSync(argv[2]!,"utf8")).toBe(bytesOf(part.package));
  if(job.cancel===part.package){stop.abort();return 143;}
  for(const file of part.files){
   const path=join(at.cwd,file.name);
   if(file.kind==="folder")mkdirSync(path);else if(file.kind==="link"){writeFileSync(join(root,"elsewhere"),"x");symlinkSync(join(root,"elsewhere"),path);}else writeFileSync(path,new Uint8Array(file.bytes));
  }
  at.out(Buffer.from(`described component (semantic_descriptor_sha256=${digest})\\n`));
  return part.tool??0;
 };
}

async function run(root:string,plan:CarriedToolPlanV1,job:Job){
 const stop=new AbortController(),seen:string[]=[],out:Buffer[]=[],err:Buffer[]=[];
 const exitCode=await runCarriedToolV1(plan,{signal:stop.signal,out:chunk=>out.push(chunk),err:chunk=>err.push(chunk),start:cargo(root,plan,job,stop,seen)});
 return{exitCode,seen,out:Buffer.concat(out),err:Buffer.concat(err),record:JSON.parse(readFileSync(join(plan.work,"report.json"),"utf8"))};
}

test("the table is closed''' + table.replace("everything but a build of one component for the target of the tool", "everything but a build of one to the most different components for the target of the tool").replace('targets:tool.targets.join("|")}', 'targets:tool.targets.join("|"),maximum:carriedToolMostPackagesV1(tool)}') + '''for(const job of jobs)test.skipIf(process.platform==="win32"&&linked(job))(`with a made-up tool: ${job.name}`,async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-artifact-tool-"));
 try{
  const tree=join(root,"t"),work=join(root,"artifact-tool"),{expected}=job;mkdirSync(tree);
  if(job.manifest!==false)writeFileSync(join(tree,"Cargo.toml"),"[workspace]\\n");
  const plan:CarriedToolPlanV1={version:1,tool:tool.id,repo:join(root,"repo"),tree,work,component:{words:["cargo","--","build"],packages:job.components.map(part=>part.package),target:"wasm32-wasip2",configuration:"prototype"}};
  expect(compileJsonSchemaSubset({$ref:"#/definitions/Plan"},schema as never).validate(plan)).toEqual([]);
  const{exitCode,seen,out,record}=await run(root,plan,job);
  expect(compileJsonSchemaSubset({$ref:"#/definitions/Report"},schema as never).validate(record)).toEqual([]);
  expect([exitCode,seen,record.failure?.step??null]).toEqual([expected.exitCode,expected.steps,expected.failed]);
  expect(record.components.map((row:{package:string})=>row.package)).toEqual(expected.components.map(row=>row.package));
  for(const [index,wanted] of expected.components.entries()){
   const row=record.components[index],folder=join(work,"returned",wanted.package);
   expect(row.failure?.step??null,wanted.package).toBe(wanted.failed);
   if(wanted.name!==null)expect(row.failure.en).toContain(wanted.name);
   if(wanted.failed!==null)expect(row.failure.en).not.toBe(row.failure.de);
   expect(existsSync(folder)?readdirSync(folder).sort():[]).toEqual([...wanted.returned].sort());
   if(wanted.returned.length>0){expect(row.digest).toBe(digest);expect(row.component).toEqual({name:`${wanted.package.replaceAll("-","_")}_0.wasm`,sha256:createHash("sha256").update(bytesOf(wanted.package)).digest("hex"),bytes:bytesOf(wanted.package).length,seconds:expect.any(Number)});expect(Number.isInteger(row.component.seconds)&&row.component.seconds>=0).toBe(true);expect(out.toString("utf8")).toContain(digest);}
  }
  expect(readdirSync(work).filter(name=>name==="components"||name.endsWith(".new"))).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

''' + process_part + worker_part
edit(TEST,
     ('returns its files below the package instead of the component"', 'returns the files of every finished component below its package, from a broken job too, and a green job without all of them is red"'),
     ('packages:"semio-a",artifactTool:"plugin-describe"', 'artifactTool:"plugin-describe"'),
     ('for(const job of [vectors.jobs[0],vectors.jobs.find(row=>row.expected.failed==="tool-run")]as Job[]){', 'for(const name of ["both files come back under their plain names","the tool refuses the component","three components come back from one build","one of three does not build, the others come back"]){\n   const job=jobs.find(row=>row.name===name)!,packages=job.components.map(part=>part.package);'),
     ('operation:{id:"cargo carried",arguments:values}', 'operation:{id:"cargo carried",arguments:{...values,packages:packages.join(",")}}'),
     ('   const paths=answer.artifacts.map((row:{path:string})=>row.path);\n', '   const paths=answer.artifacts.map((row:{path:string})=>row.path),bad=job.expected.components.filter(row=>row.failed!==null);\n   expect(paths).toEqual(["cargo.log",...job.expected.components.flatMap(row=>row.returned.map(file=>`${row.package}/${file}`))]);\n   expect(answer.result).toMatchObject({tool:"plugin-describe",components:packages.map(name=>({package:name}))});\n'))
held = new[TEST]
begin = held.index("   if(job.expected.failed===null){\n")
end = held.index("  }\n }finally", begin)
new[TEST] = held[:begin] + '''   expect([answer.status,answer.exitCode]).toEqual([job.expected.exitCode===0?"done":"failed",job.expected.exitCode]);
   if(bad.length>0)expect([answer.fault.en.startsWith(`${bad.length} of ${packages.length} components failed, the first is ${bad[0]!.package}: step ${bad[0]!.failed} failed`),answer.fault.de.startsWith(`${bad.length} von ${packages.length} Komponenten`)]).toEqual([true,true]);
''' + held[end:]
held = new[TEST]
mark = "  }\n }finally{rmSync(root,{recursive:true,force:true});}\n});"
assert held.endswith(mark) or held.rstrip().endswith(mark), "end of the worker test"
at = held.rindex(mark)
held = held[:at] + '''  }
  const job=jobs.find(row=>row.name==="three components come back from one build")!;
  for(const spoil of [(folder:string)=>rmSync(folder,{recursive:true}),(folder:string)=>rmSync(join(folder,"descriptor.json")),(folder:string)=>writeFileSync(join(folder,"more.txt"),"x")]){
   const begun=await operations.begin({version:1,kind:"operation",nonce:"3".repeat(32),operation:{id:"cargo carried",arguments:{...values,packages:"semio-a,semio-b,semio-c"}},target:{kind:"worker",name:"g1-m04"},cut:{},language:"en",budget:{seconds:600,memoryMegabytes:2048},carriedSource}as never,signal);
   if(begun.kind!=="run")throw Error(JSON.stringify(begun));
   const plan=JSON.parse(begun.argv[2]!)as CarriedToolPlanV1,ran=await run(root,plan,job);expect(ran.exitCode).toBe(0);
   spoil(join(plan.work,"returned","semio-b"));
   const ended=await begun.finish({exitCode:0,stdout:ran.out,stderr:ran.err}),answer=JSON.parse(new TextDecoder().decode(ended.stdout));begun.dispose();
   expect(remoteOperationProblemV1("Result",answer)).toBeUndefined();
   expect([ended.exitCode,answer.status,answer.fault.code]).toEqual([1,"failed","artifact"]);
   expect(answer.fault.en).toContain("1 of 3 components failed, the first is semio-b: step tool-files failed");
   expect(answer.artifacts.map((row:{path:string})=>row.path)).toEqual(["cargo.log","semio-a/descriptor.semio","semio-a/descriptor.json","semio-c/descriptor.semio","semio-c/descriptor.json"]);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
'''
new[TEST] = held
assert new[TEST].count("tool-files failed") == 1 and new[TEST].count("for(const spoil of") == 1
edit(A + "🧪️tests/🚪️surface/🟦️.test.ts",
     ("takes a tool for a carried component build by its id", "takes a tool for a carried build of one or several components by its id"),
     ('"--packages=semio-a","--lib"', '"--packages=semio-a,semio-b","--lib"'))
