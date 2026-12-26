"""🗝️ NOT published (decision on the morning of 2026-12-24): native binaries come back and the profile takes declared overrides. python3 fleet-native-patch.py <root>; nothing is written unless every anchor occurs exactly once. Afterwards run 🧳️carried-source/🧪️tests/🐍️.py, then the tests."""
import os, pathlib, sys
root = pathlib.Path(sys.argv[1])
base = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation"
out = {}
def edit(path, *pairs):
    file = base / path; text = out.get(file) or file.read_text("utf8")
    for old, new in pairs:
        if text.count(old) != 1: sys.exit(f"{path}: {text.count(old)} x {old[:110]}")
        text = text.replace(old, new)
    out[file] = text
S = "🧳️carried-source/"
edit(S + "🧬️schema/🔣️.json",
 ('"environment": {"SEMIO_OFFLOAD": "never"}', '"environment": {"SEMIO_OFFLOAD": "never"},\n    "native": "native",\n    "packageLevels": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json"'),
 ('        {"name": "lib", "kind": "flag", "flag": "--lib"},', '''        {"name": "lib", "kind": "flag", "flag": "--lib"},
        {"name": "bins", "kind": "token", "flag": "--bins", "pattern": "^[A-Za-z0-9][A-Za-z0-9_-]{0,99}(,[A-Za-z0-9][A-Za-z0-9_-]{0,99}){0,7}$"},
        {"name": "profileOptions", "kind": "token", "flag": "--profile-options", "pattern": "^(opt-level|debug|debug-assertions|overflow-checks|codegen-units|lto|strip|panic)=[a-z0-9-]{1,16}(,(opt-level|debug|debug-assertions|overflow-checks|codegen-units|lto|strip|panic)=[a-z0-9-]{1,16}){0,7}$"},
        {"name": "packageLevels", "kind": "flag", "flag": "--package-levels"},'''))
edit(S + "🟦️.ts",
 ('/** 🦀️ The words after `repo` that run the validated arguments of the operation in the lane `tree`, through the Cargo ingress of the worker\'s own checkout. */\nexport function carriedCargoArgumentsV1(values:Readonly<Record<string,unknown>>,tree:string):readonly string[]{',
  '''/** 🎚️ One optimisation level of a package, as the constraints of the repository name it. */
export type CarriedPackageLevelV1=Readonly<{package:string;optLevel:string}>;

const toml=(value:string):string=>/^(\\d+|true|false)$/u.test(value)?value:JSON.stringify(value);

/** 🎚️ The overrides of the Cargo profile of a configuration (`dev` for prototype): the levels of the packages first, then the named options.
 * @see https://doc.rust-lang.org/cargo/reference/config.html#profile */
export function carriedProfileArgumentsV1(values:Readonly<Record<string,unknown>>,levels:readonly CarriedPackageLevelV1[]):readonly string[]{
 const profile=`profile.${values.configuration==="prototype"?"dev":"release"}`,options=values.profileOptions===undefined?[]:String(values.profileOptions).split(",").map(option=>option.split("=")as[string,string]);
 if(new Set(options.map(option=>option[0])).size!==options.length)throw new CarriedSourceErrorV1("repeated-option");
 return[...levels.map(row=>`${profile}.package.${JSON.stringify(row.package)}.opt-level=${toml(row.optLevel)}`),...options.map(([name,value])=>`${profile}.${name}=${toml(value)}`)].flatMap(option=>["--config",option]);
}

/** 🗝️ The executables of the named binaries in Cargo's JSON report, each with its path below the output folder. */
export function carriedBinariesV1(stdout:string,bins:readonly string[],configuration:string):readonly Readonly<{source:string;path:string}>[]{
 const wanted=new Set(bins),found=new Map<string,Readonly<{source:string;path:string}>>();
 for(const line of stdout.split("\\n")){
  if(!line.startsWith("{"))continue;
  let message:Readonly<{reason?:unknown;executable?:unknown;target?:Readonly<{name?:unknown;kind?:unknown}>}>;
  try{message=JSON.parse(line);}catch{continue;}
  const name=message.target?.name,kind=message.target?.kind;
  if(message.reason!=="compiler-artifact"||typeof message.executable!=="string"||typeof name!=="string"||!wanted.has(name)||!Array.isArray(kind)||!kind.includes("bin"))continue;
  found.set(name,{source:message.executable,path:`${schema.policy.native}/${configuration}/${message.executable.split(/[\\\\/]/u).pop()}`});
 }
 return[...found.values()].sort((left,right)=>left.path<right.path?-1:1);
}

/** 🦀️ The words after `repo` that run the validated arguments of the operation in the lane `tree`, through the Cargo ingress of the worker's own checkout. */
export function carriedCargoArgumentsV1(values:Readonly<Record<string,unknown>>,tree:string,levels:readonly CarriedPackageLevelV1[]=[]):readonly string[]{'''),
 ('...values.lib===true?["--lib"]:[],', '...values.lib===true?["--lib"]:[],...values.bins===undefined?[]:String(values.bins).split(",").flatMap(name=>["--bin",name]),'),
 ('...values.tests===true?["--tests"]:[],', '...values.tests===true?["--tests"]:[],...carriedProfileArgumentsV1(values,levels),'))
edit(S + "🧬️schema/🔣️.json",
 ('      "busy": "the source lane', '      "repeated-option": "a profile option is named twice",\n      "levels": "the source has no readable package levels at {path}",\n      "busy": "the source lane'),
 ('      "busy": "die Quell-Lane', '      "repeated-option": "eine Profiloption ist doppelt genannt",\n      "levels": "die Quelle hat keine lesbaren Paketstufen unter {path}",\n      "busy": "die Quell-Lane'))
edit("👷️worker/🟦️.ts",
 ('import {CARRIED_SOURCE_OPERATION_V1,CARRIED_SOURCE_POLICY_V1,carriedCargoArgumentsV1,', 'import {CARRIED_SOURCE_OPERATION_V1,CARRIED_SOURCE_POLICY_V1,carriedBinariesV1,carriedCargoArgumentsV1,type CarriedPackageLevelV1,'),
 ('    carriedWords=carriedCargoArgumentsV1(request.operation.arguments,carried.directory);', '''    let levels:readonly CarriedPackageLevelV1[]=[];
    if(request.operation.arguments.packageLevels===true)try{levels=JSON.parse(readFileSync(join(carried.directory,...CARRIED_SOURCE_POLICY_V1.packageLevels.split("/")),"utf8")).groups.repository.native.map((row:CarriedPackageLevelV1)=>{if(!/^[A-Za-z0-9_-]{1,100}$/u.test(row.package)||!/^([0-3]|s|z)$/u.test(row.optLevel))throw Error(row.package);return{package:row.package,optLevel:row.optLevel};});}catch{throw new CarriedSourceErrorV1("levels",{path:CARRIED_SOURCE_POLICY_V1.packageLevels});}
    carriedWords=carriedCargoArgumentsV1(request.operation.arguments,carried.directory,levels);'''),
 ('found=wanted?cargoWasmArtifactsV1(out,String(named.packages).split(","),String(named.target),String(named.configuration)):[],', 'bins=named.action==="build"&&streams.exitCode===0&&named.bins!==undefined?String(named.bins).split(","):[],binaries=carriedBinariesV1(out,bins,String(named.configuration)),found=[...wanted&&bins.length===0?cargoWasmArtifactsV1(out,String(named.packages).split(","),String(named.target),String(named.configuration)):[],...binaries],'),
 ('       if(store===undefined)throw Error("no content store");\n       writeFileSync', '       if(binaries.length!==bins.length)throw Error("the build reported no executable of a named binary");\n       if(store===undefined)throw Error("no content store");\n       writeFileSync'))
edit("🔌️client/🟦️.ts",
 ('import {mkdtempSync,rmSync,writeFileSync} from "node:fs";', 'import {chmodSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";'),
 ('content,instance,output:input.output,signal:cancelled});}\n      catch(error)', 'content,instance,output:input.output,signal:cancelled});if(input.source!==undefined&&process.platform!=="win32")for(const [index,item] of result.artifacts.entries())if(item.path.startsWith(CARRIED_SOURCE_POLICY_V1.native+"/"))chmodSync(written[index]!,0o755);}\n      catch(error)'))
edit(S + "🧪️tests/🐍️.py",
 ('    return words + (["--", case["filter"]]', '''    words += [word for name in (case["bins"].split(",") if "bins" in case else []) for word in ("--bin", name)]
    profile = "profile." + {"prototype": "dev", "release": "release"}[case["configuration"]]
    toml = lambda value: value if value.isdigit() or value in ("true", "false") else f'"{value}"'
    overrides = [f'{profile}.package."{name}".opt-level={toml(level)}' for name, level in (LEVELS if case.get("packageLevels") else [])]
    overrides += [f"{profile}.{option.split('=')[0]}={toml(option.split('=')[1])}" for option in (case["profileOptions"].split(",") if "profileOptions" in case else [])]
    words += [word for option in overrides for word in ("--config", option)]
    return words + (["--", case["filter"]]'''),
 ('def rows(files):', 'LEVELS = [("regalloc2", "3"), ("semio-a", "s")]\n\n\ndef rows(files):'),
 ('    {"action": "test",', '    {"action": "build", "configuration": "prototype", "packages": "semio-os-mcp", "bins": "semio-os-mcp", "packageLevels": True, "profileOptions": "opt-level=1,debug=false,lto=off", "workspace": "."},\n    {"action": "test",'),
 ('"commands": [', '"levels": [{"package": name, "optLevel": level} for name, level in LEVELS], "commands": ['))
edit(S + "🧪️tests/🟦️.test.ts",
 ('expect(carriedCargoArgumentsV1(row.arguments as never,"/lane/t")).toEqual(row.expected);', 'expect(carriedCargoArgumentsV1(row.arguments as never,"/lane/t",(row.arguments as{packageLevels?:boolean}).packageLevels?vectors.levels:[])).toEqual(row.expected);\n expect(()=>carriedCargoArgumentsV1({...vectors.commands[0]!.arguments,profileOptions:"debug=0,debug=1"},"/lane/t")).toThrow("twice");'),
 ('test("a worker refuses the operation without a source', '''test("a worker returns a named native binary, reads the package levels from the source and fails without the binary or the levels",()=>sandbox(async({source,checkout,lane,held,send})=>{
 const levels=schema.policy.packageLevels,arguments_={action:"build",configuration:"prototype",packages:"semio-a",bins:"semio-a",packageLevels:true,profileOptions:"opt-level=1",workspace:["."]};
 put(source,{...FILES,[levels]:JSON.stringify({groups:{repository:{native:[{package:"semio-b",optLevel:"3",reason:"x"}]}}})});
 const operations=worker({artifacts:async()=>({content:held.content,instance:"i"}),carried:{lane,checkout}}),run=await operations.begin(ask(await send(),arguments_),signal);if(run.kind!=="run")throw Error(JSON.stringify(run));
 expect(run.argv.join(" ")).toContain('--bin semio-a --config profile.dev.package."semio-b".opt-level=3 --config profile.dev.opt-level=1');
 const file=join(checkout,"semio-a");writeFileSync(file,"binary");
 const line=(kind:string)=>Buffer.from(JSON.stringify({reason:"compiler-artifact",package_id:"path+file:///r/a#semio-a@0.1.0",target:{name:"semio-a",kind:[kind]},executable:file,filenames:[file]}));
 const answer=async(stdout:Buffer)=>JSON.parse(new TextDecoder().decode((await run.finish({exitCode:0,stdout,stderr:Buffer.alloc(0)})).stdout));
 const done=await answer(line("bin"));expect(remoteOperationProblemV1("Result",done)).toBeUndefined();expect(done.artifacts.map((row:{path:string})=>row.path)).toEqual(["cargo.log","native/prototype/semio-a"]);expect(done.artifacts[1].sha256).toBe(sha("binary"));
 expect(await answer(line("test"))).toMatchObject({status:"failed",fault:{code:"artifact"}});run.dispose();
 rmSync(join(source,levels));expect(await operations.begin(ask(await send(),arguments_),signal)).toMatchObject({kind:"fail",message:expect.stringContaining("package levels")});
}));

test("a returned native binary is executable here, the log is not, and folder and output stay here",async()=>{
 if(process.platform==="win32")return;
 const root=mkdtempSync(join(tmpdir(),"semio-carried-client-")),output=join(root,"out"),request={version:1 as const,manifest:"a".repeat(64),bytes:1,files:1};let wire:any;
 const artifacts=["cargo.log","native/prototype/semio-a"].map(path=>({path,sha256:"b".repeat(64),bytes:1}));
 const own={scratch:root,registry:join(root,"registry"),progress:()=>{},states:()=>{},ports:{replica:{origin:"requester",cut:async()=>undefined,ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>[{origin:"g1-m04"}],fleetWorkers:async()=>({own:"requester",workers:[{origin:"g1-m04",properties:[{name:"OSFamily",value:"macos"},{name:"Arch",value:"arm64"}],concurrency:1,running:0,draining:false}]}),openSession:async()=>({endpoint:"http://fixture.invalid",content:{missing:async()=>[]},instance:"i",token:undefined,executionToken:undefined,workspace:undefined}),sendSource:async()=>request,ship:async({spec}:any)=>{wire=JSON.parse(readFileSync(spec.files.values().next().value,"utf8"));return{digest:{hash:"a",size_bytes:1},files:1,bytes:1,uploaded:1,repair:async()=>{},release:async()=>{}};},execute:async()=>({kind:"done"as const,actionResult:{},cached:false,origin:"g1-m04"}),read:async()=>({directory:new Map(),files:new Map(),exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify({version:1,kind:"operation",origin:"g1-m04",operation:"cargo carried",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""},artifacts}))}),fetchArtifacts:async(input:any)=>input.artifacts.map((item:any)=>{const path=join(input.output,item.path);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"x",{mode:0o600});return path;})}};
 try{
  expect(await runFleetRunCliV1(root,["run","--on=g1-m04","--platform=darwin-arm64","cargo","carried","--source="+root,"--action=build","--configuration=prototype","--packages=semio-a","--bins=semio-a","--output="+output,"."],{SEMIO_LANGUAGE:"en"},()=>{},own as never)).toBe(0);
  expect(artifacts.map(item=>statSync(join(output,item.path)).mode&0o111)).toEqual([0,0o111]);
  expect(wire.carriedSource).toEqual(request);expect(JSON.stringify(wire)).not.toContain(root);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a worker refuses the operation without a source'''),
 ('import{remoteRunArgumentsV1}from"../../⌨️command/🟦️.ts";', 'import{remoteRunArgumentsV1,runFleetRunCliV1}from"../../⌨️command/🟦️.ts";'))
for file, text in out.items(): file.with_name(file.name + ".tmp~").write_text(text, "utf8")
for file in out: os.replace(file.with_name(file.name + ".tmp~"), file)
print(len(out), "files")
