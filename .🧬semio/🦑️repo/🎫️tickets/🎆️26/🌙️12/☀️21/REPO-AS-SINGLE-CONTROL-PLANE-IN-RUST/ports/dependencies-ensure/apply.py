"""Repair of `repo dependencies ensure`. Checks by default (copies in staged/); writes the live tree only with --apply."""
import json, re, sys, pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "bun.lock").exists())
LIBRARY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
DEPENDENCIES = LIBRARY + "⚡️caching/🚀️bootstrap/📦️dependencies/"
STORAGE = DEPENDENCIES + "💾️storage/🟦️.ts"
TEXT_SCHEMA = DEPENDENCIES + "🚦️concurrent/🧬️schema/🔣️.json"
PROVISION = LIBRARY + "🎛️commands/🗂️registry/🥾️provision/🟦️.ts"
REGISTRY = LIBRARY + "🎛️commands/🗂️registry/🔣️.json"
REGISTRY_SCHEMA = LIBRARY + "🎛️commands/🗂️registry/🧬️schema/🔣️.json"
DESCRIPTOR = "🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts"
GATEWAY = "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🟦️.ts"
CORE = DEPENDENCIES + "🚦️concurrent/🟦️.ts"
CONCURRENT_STORAGE = DEPENDENCIES + "🚦️concurrent/💾️storage/🟦️.ts"
ORACLE = DEPENDENCIES + "🚦️concurrent/🧪️tests/🐍️.py"
COLLECT_CASES = DEPENDENCIES + "🚦️concurrent/🧪️tests/🔣️.json"
DEAD = LIBRARY + "🎛️commands/🛠️dev/mcp-compiler-setup.ts"
COLLECTION_SCHEMA = DEPENDENCIES + "♻️collection/🧬️schema/🔣️.json"
COLLECTION_CASES = DEPENDENCIES + "♻️collection/🧪️tests/🔣️.json"
PREPARATION = LIBRARY + "🎛️commands/🛠️dev/mcp-native-preparation.ts"
DEV = LIBRARY + "🎛️commands/🛠️dev/🟦️.ts"
COMMAND = LIBRARY + "🏗️build/⌨️command/📦️dependencies/🟦️.ts"

TEXTS = {
    "en": {"scopeStarted": "Dependency scope {done}/{total}: {scope}.", "scopeStaging": "Writing dependency inputs {done}/{total} ({files} files)."},
    "de": {"scopeStarted": "Abhängigkeits-Bereich {done}/{total}: {scope}.", "scopeStaging": "Abhängigkeits-Eingaben werden geschrieben {done}/{total} ({files} Dateien)."},
}
REFUSED = {
    "en": "Later: dependency scope {scope} is not installed now. {free} MiB are free, it needs {required} MiB and {floor} MiB must stay free. Finished scopes stay and the published generations are untouched. Free space, then run `repo dependencies ensure` again.",
    "de": "Später: Der Abhängigkeits-Bereich {scope} wird jetzt nicht installiert. {free} MiB sind frei, er braucht {required} MiB und {floor} MiB müssen frei bleiben. Fertige Bereiche bleiben und die veröffentlichten Generationen bleiben unberührt. Platz schaffen und dann `repo dependencies ensure` erneut ausführen.",
}
HELD = {
    "en": "Not provisioning the dependencies unasked: {free} MiB are free and {floor} MiB must stay free. Free space, then run `repo dependencies ensure`.",
    "de": "Die Abhängigkeiten werden nicht ungefragt bereitgestellt: {free} MiB sind frei und {floor} MiB müssen frei bleiben. Platz schaffen und dann `repo dependencies ensure` ausführen.",
}
SHARING_TEST = """
test("a restore beside a generation with the same files takes no space of its own again, and still proves the publisher's tree",async()=>{
 const{reshareRestoredUnitV1}=await import("../../../📦️dependencies/🫂️reshare/🟦️.ts");
 const store=directory("share-store"),one=directory("share-one"),plain=directory("share-plain"),shared=directory("share-shared");populate(one);
 expect(await fleetInstallPublishV1(request(one,store))).toBe(true);
 expect(await fleetInstallRestoreV1(request(plain,store))).toBe(true);
 let files=0;
 expect(await fleetInstallRestoreV1({...request(shared,store),unpacked:async unit=>{const row=await reshareRestoredUnitV1(shared,unit,[one],()=>{});files+=row.files;}})).toBe(true);
 expect(await scanOf(shared)()).toEqual(await scanOf(one)());
 expect(files).toBeGreaterThan(60);
 if(process.platform!=="darwin")return;
 const own=(root:string):number=>{
  const paths:string[]=[],collect=(path:string)=>{for(const name of readdirSync(path)){const child=join(path,name),facts=lstatSync(child);if(facts.isDirectory())collect(child);else if(facts.isFile()&&facts.size>0)paths.push(child);}};
  collect(join(root,"node_modules"));
  const answer=Bun.spawnSync(["python3","-I",join(import.meta.dir,"../../../📦️dependencies/🫂️reshare/🧪️tests/🐍️.py"),"measure",...paths]);
  expect(answer.exitCode,answer.stderr.toString()).toBe(0);
  return(JSON.parse(answer.stdout.toString())as number[]).reduce((sum,size)=>sum+size,0);
 };
 const before=own(plain),after=own(shared);
 console.log(`private bytes of a restored tree: ${before} without sharing, ${after} with sharing`);
 expect(before).toBeGreaterThan(0);expect(after).toBe(0);
});
"""
STALE = {
    "en": "The locked dependencies are out of date, so this server does not rebuild. Run `repo dependencies ensure`, then start it again.",
    "de": "Die gesperrten Abhängigkeiten sind veraltet, deshalb baut dieser Server nicht neu. `repo dependencies ensure` ausführen, dann neu starten.",
}
ANNOUNCER = """/** 📣️ Writes one bilingual progress line of the dependency producer, the line the MCP gateway forwards to its client. */
async function announceJavascriptDependencyV1(name:"scopeStarted"|"scopeStaging",values:Readonly<Record<string,string|number>>,control:ResourceLeaseControl):Promise<void>{await writeOwnedCommandOutputV1(process.stderr,"[DATA] "+concurrentTextV1(resolveLanguageV1(concurrentProtocolV1.languages,[],process.env).language,name,values)+"\\n",control);}
"""
STARTED = 'await announceJavascriptDependencyV1("scopeStarted",{done:fresh.indexOf(row)+1,total:fresh.length,scope:row.scope},control);'
STAGING = "if(input===batch.files[0])await announce({done:group.batches.indexOf(batch)+1,total:group.batches.length,files:batch.files.length});"

files = {}


def read(path):
    return files.get(path) or (ROOT / path).read_text()


def once(path, anchor, new):
    text = read(path)
    if text.count(anchor) != 1:
        sys.exit(f"{path}: anchor found {text.count(anchor)} times: {anchor[:80]}")
    files[path] = text.replace(anchor, new)


def storage():
    once(STORAGE, "let purges=0;for(const row of fresh){", "let purges=0;for(const row of fresh){" + STARTED)
    head = "charge();await advance();const selected=batch.roots[0]!,parts="
    once(STORAGE, head, STAGING + head)
    signature = "async function stageJavascriptDependencyDescriptorGroupV1(directory:string,value:unknown,control:ResourceLeaseControl,checkpoint:()=>void"
    once(STORAGE, signature + "):", signature + ",announce:(values:Readonly<{done:number;total:number;files:number}>)=>Promise<void>=async()=>{}):")
    driver = "async function runJavascriptDependencyStoreProducerV1("
    once(STORAGE, driver, ANNOUNCER + driver)
    once(STORAGE, "stageJavascriptDependencyDescriptorGroupV1(store.root,freshMaterial.group,control,checkpoint)", 'stageJavascriptDependencyDescriptorGroupV1(store.root,freshMaterial.group,control,checkpoint,values=>announceJavascriptDependencyV1("scopeStaging",values,control))')
    once(STORAGE, 'import {resolveLanguageV1} from "', 'import {javascriptDependencyPublicationStepsV1,pacedCustodyCheckV1} from "../🪜️pacing/🟦️.ts";\nimport {resolveLanguageV1} from "')
    once(STORAGE, "requireJavascriptDependencyStoreFrameV1(workspace,store,control);},started=performance.now(),", "requireJavascriptDependencyStoreFrameV1(workspace,store,control);},paced=pacedCustodyCheckV1(checkpoint,control.signal),started=performance.now(),")
    for call in ("captureJavascriptDependencyDescriptorInputsV1(store.root,material([row]).group,control,", "captureJavascriptDependencyDescriptorInputsV1(store.root,oldMaterial.group,control,"):
        once(STORAGE, call + "checkpoint)", call + "paced)")
    once(STORAGE, "freshMaterial.group,control,checkpoint,values=>", "freshMaterial.group,control,paced,values=>")
    text = read(STORAGE)
    start = text.index(" const produced=await withJavascriptDependencyBindingsGateReleaseV1(frame,")
    end = text.index("/** 📌️ Pins the generations a producer is about to create")
    body = text[start:end]
    if not body.endswith("\n }\n") and not body.endswith("\n}\n"):
        sys.exit("storage: driver body has an unexpected end")
    inner = body[: body.rstrip().rindex("}")]
    inner = inner.replace("runJavascriptDependencyStoreProducerV1(workspace,store,control,selection)", "runJavascriptDependencyStoreProducerV1(workspace,store,control,step)")
    inner = inner.replace("retireJavascriptDependencyPreservationsInStoreV1(workspace,store,control,selection)", "retireJavascriptDependencyPreservationsInStoreV1(workspace,store,control,step)")
    loop = ' const{javascriptDeclaredScopesV1}=await import("../../../../🏗️build/🚀️bootstrap/🟦️.ts");\n const later:unknown[]=[];\n for(const step of javascriptDependencyPublicationStepsV1(selection,javascriptDeclaredScopesV1(workspace))){\n  if(later.length&&step===selection)break;\n  try{\n' + "".join("  " + line + "\n" for line in inner.rstrip("\n").split("\n")) + "  }catch(error){\n   if(javascriptDependencyLaterV1(error)===undefined)throw error;\n   later.push(error);\n  }\n }\n if(later.length)throw later[0];\n}\n"
    files[STORAGE] = text[:start] + loop + text[end:]


def texts():
    lines = read(TEXT_SCHEMA).split("\n")
    marks = [i for i, line in enumerate(lines) if line.lstrip().startswith('"budgetTooSmall":')]
    if len(marks) != 2:
        sys.exit(f"text schema: expected 2 tables, found {len(marks)}")
    for language, index in reversed(list(zip(("en", "de"), marks))):
        indent = lines[index][: len(lines[index]) - len(lines[index].lstrip())]
        lines[index:index] = [f"{indent}{json.dumps(k)}: {json.dumps(v, ensure_ascii=False)}," for k, v in TEXTS[language].items()]
    files[TEXT_SCHEMA] = "\n".join(lines)


def mcp():
    once(REGISTRY, '    "provisionFailed": {', '    "dependenciesStale": {\n' + f'      "en": {json.dumps(STALE["en"])},\n      "de": {json.dumps(STALE["de"], ensure_ascii=False)}\n' + '    },\n    "provisionFailed": {')
    once(REGISTRY_SCHEMA, '"provisionFailed", "unknownCommand"]', '"provisionFailed", "dependenciesStale", "unknownCommand"]')
    once(REGISTRY_SCHEMA, '        "provisioning": {', '        "dependenciesStale": { "$ref": "#/definitions/LocalizedText" },\n        "provisioning": {')
    once(PROVISION, "/** 🥾️ Builds the dependency gate for root commands.", """/** 🛑️ Refuses instead of provisioning, for a server that must answer at once: the message names the repairing command. */
export async function requireCurrentRootDependenciesV1(root: string, registry: RootCommandRegistryV1, environment: Readonly<Record<string, string | undefined>> = process.env): Promise<void> {
  const current = currentDependencyStampV1(root);
  if (current !== undefined && await readDependencyStampV1(root) === current.key) return;
  throw new Error(registry.labels.dependenciesStale![resolveBuildHelpLanguageV1(registry.languages, [], environment)]!);
}

/** 🥾️ Builds the dependency gate for root commands.""")

    once(REGISTRY, '    "provisionFailed": {', '    "provisioningRunning": {\n      "en": "Still provisioning the dependencies ({seconds} s).",\n      "de": "Die Abhängigkeiten werden noch bereitgestellt ({seconds} s)."\n    },\n    "provisionFailed": {')
    once(REGISTRY_SCHEMA, '"dependenciesStale", "unknownCommand"]', '"dependenciesStale", "provisioningRunning", "unknownCommand"]')
    once(REGISTRY_SCHEMA, '        "provisioning": {', '        "provisioningRunning": { "$ref": "#/definitions/LocalizedText" },\n        "provisioning": {')
    once(PREPARATION, "mode:ReturnType<typeof readBuildMode>){", 'mode:ReturnType<typeof readBuildMode>,provisioning:"run"|"auto"="run"){\n  let tell=(line:string)=>console.error(line);')
    once(PREPARATION, "const [{ ensureRootDependenciesV1 }, { rootCommandRegistryV1 }] = await Promise.all([import(\"../🗂️registry/🥾️provision/🟦️.ts\"), import(\"../🗂️registry/🟦️.ts\")]);", 'const [{ mcpProvisioningV1, provisionMcpDependenciesV1 }, { resolveMcpBinaryPath }] = await Promise.all([import("./mcp-dependencies.ts"), import("../../../../../💻️os/🔨️modules/🌉️mcp/📦️binary/🟦️.ts")]);')
    once(PREPARATION, '(environment, active) => ensureRootDependenciesV1(workspace, rootCommandRegistryV1(), "dev", active, environment), stage);', '(environment, active) => provisionMcpDependenciesV1(workspace, provisioning === "run" ? "run" : await mcpProvisioningV1(workspace, environment, (root, variables) => resolveMcpBinaryPath(root, variables, process.platform)), tell, active, environment), stage);')
    once(PREPARATION, "(environment, active) => provisionMcpDependenciesV1", "async (environment, active) => provisionMcpDependenciesV1")
    once(PREPARATION, "const stageNative=async(target:string,progress:(line:string)=>void,signal:AbortSignal,checkout?:HeldMcpCheckoutV1):Promise<number>=>{", "const stageNative=async(target:string,progress:(line:string)=>void,signal:AbortSignal,checkout?:HeldMcpCheckoutV1):Promise<number>=>{\n          tell=progress;")
    once(DEV, "const {withPrerequisite,prepareCompiler,stageNative}=await createMcpNativePreparationV1(this.root,invocation,control,mode);", 'const {withPrerequisite,prepareCompiler,stageNative}=await createMcpNativePreparationV1(this.root,invocation,control,mode,"auto");')


def gateway():
    once(GATEWAY, "      capabilities: { tools: listChanged, resources: { ...listChanged, subscribe: true }, prompts: listChanged },", "      capabilities: { logging: {}, tools: listChanged, resources: { ...listChanged, subscribe: true }, prompts: listChanged },")
    once(GATEWAY, "  private initialized = false;\n", "  private initialized = false;\n  private readonly notices: string[] = [];\n")
    once(GATEWAY, '    if (frame.method === "notifications/initialized") this.initialized = true;\n', '    if (frame.method === "notifications/initialized") {\n      this.initialized = true;\n      for (const line of this.notices.splice(0)) this.announce(line);\n    }\n')
    once(GATEWAY, "  markUsable(): void {", '  /** 📣️ Tells the client what the launcher is doing; a line before the handshake ends is kept until then. */\n  announce(line: string): void {\n    if (this.closed) return;\n    if (!this.initialized && !this.modern) return void this.notices.push(line);\n    this.ports.toClient({ jsonrpc: "2.0", method: "notifications/message", params: { level: "info", logger: "semio-os-mcp", data: line } });\n  }\n\n  markUsable(): void {')
    once(GATEWAY, "    const log = (line: string): void => void process.stderr.write(`${line}\\n`);\n", '    let announce: (line: string) => void = () => {};\n    const log = (line: string): void => {\n      process.stderr.write(`${line}\\n`);\n      if (line.startsWith("[semio-os-mcp] dependencies: ")) announce(line);\n    };\n')
    once(GATEWAY, "    const gateway = new WarmMcpGateway({\n", "    const gateway: WarmMcpGateway = new WarmMcpGateway({\n")
    text = read(GATEWAY)
    start = text.index("    const gateway: WarmMcpGateway = new WarmMcpGateway({\n")
    end = text.index("\n    });\n", start) + len("\n    });\n")
    files[GATEWAY] = text[:end] + "    announce = (line) => gateway.announce(line);\n" + text[end:]


def custody():
    once(DESCRIPTOR, "export function artifactRelativeFlushDeferredV1():boolean{return artifactRelativeDeferredFlushesV1>0;}\n", "export function artifactRelativeFlushDeferredV1():boolean{return artifactRelativeDeferredFlushesV1>0;}\nconst artifactRelativeFreshRosterV1=new AsyncLocalStorage<true>();\n/** 🌱️ Inside `body` an exclusive creation skips the whole-roster comparison of its parent, which is quadratic over a large new tree; the caller compares every complete roster once afterwards. Exclusive creation still refuses an existing name. */\nexport function withArtifactRelativeFreshRosterV1<T>(body:()=>Promise<T>):Promise<T>{return artifactRelativeFreshRosterV1.run(true,body);}\n")
    once(DESCRIPTOR, 'import{createRequire}from"node:module";', 'import{createRequire}from"node:module";\nimport{AsyncLocalStorage}from"node:async_hooks";')
    once(DESCRIPTOR, 'const beforeNames=await creationNames();if(beforeNames.includes(name))throw Error("Absent relative creation name required");', 'const fresh=artifactRelativeFreshRosterV1.getStore()===true&&!retentionCreationRosters.has(frame),beforeNames=fresh?[]:await creationNames();if(beforeNames.includes(name))throw Error("Absent relative creation name required");')
    once(DESCRIPTOR, "delta=async()=>{guard();const names=await creationNames();", "delta=async()=>{guard();if(fresh)return;const names=await creationNames();")
    once(DESCRIPTOR, 'const beforeNames=await creationNames();if(beforeNames.includes(name))throw Error("Absent Windows relative creation name required");', 'const fresh=artifactRelativeFreshRosterV1.getStore()===true&&!windowsRetentionRosters.has(frame),beforeNames=fresh?[]:await creationNames();if(beforeNames.includes(name))throw Error("Absent Windows relative creation name required");')
    once(DESCRIPTOR, "const delta=async()=>{guard();if(JSON.stringify(await creationNames())!==JSON.stringify(windowsRetentionRosters", "const delta=async()=>{guard();if(fresh)return;if(JSON.stringify(await creationNames())!==JSON.stringify(windowsRetentionRosters")
    once(STORAGE, "await withArtifactRelativeDirectoryV1(directory,check,async root=>{const role=await root.entry(", "await withArtifactRelativeFreshRosterV1(()=>withArtifactRelativeDirectoryV1(directory,check,async root=>{const role=await root.entry(")
    once(STORAGE, "await root.sync();});const result=Object.freeze({group,directories,files", "await root.sync();}));const result=Object.freeze({group,directories,files")
    once(STORAGE, 'import {javascriptDependencyPublicationStepsV1,', 'import {withArtifactRelativeFreshRosterV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";\nimport {javascriptDependencyPublicationStepsV1,')
    once(STORAGE, "base=>writeJavascriptDependencyReadyDescriptorV1(", "base=>{checkpoint();return writeJavascriptDependencyReadyDescriptorV1(")
    once(STORAGE, "store.root,row.plan.generation,text.text,control,checkpoint));if(sha!==text.sha256)", "store.root,row.plan.generation,text.text,control,checkpoint);});if(sha!==text.sha256)")
    once(STORAGE, "result=resumed??await publishJavascriptDependencyPreservingSourceDescriptorV1(", "result=resumed??(checkpoint(),await publishJavascriptDependencyPreservingSourceDescriptorV1(")
    once(STORAGE, "sourceTransitionMayBeUnresolved=true;}),lapC=performance.now();", "sourceTransitionMayBeUnresolved=true;})),lapC=performance.now();")


def retention():
    once(TEXT_SCHEMA, '"pressureGraceMilliseconds": 0,\n', '"pressureGraceMilliseconds": 0,\n          "unfinishedMilliseconds": 3600000,\n')
    once(CORE, "export type ConcurrentRowV1=Readonly<{name:string;modifiedAtMs:number}>;", "export type ConcurrentRowV1=Readonly<{name:string;modifiedAtMs:number;unfinished?:boolean}>;")
    once(CORE, "return{name:row.name,since,age,needed,isRollback};", "return{name:row.name,since,age,needed,isRollback,young:row.unfinished===true&&age<policy.unfinishedMilliseconds};")
    once(CORE, "const due=rows.filter(row=>row.age>=row.needed),collect=due.slice(", "const short=input.neededBytes!==undefined&&input.freeBytes!==undefined&&input.freeBytes<input.neededBytes,ready=rows.filter(row=>row.age>=row.needed),due=[...ready.filter(row=>!row.young),...short?ready.filter(row=>row.young):[]],collect=due.slice(")
    once(CORE, "keep=rows.filter(row=>row.age<row.needed).map(", "keep=rows.filter(row=>row.age<row.needed||row.young&&!short).map(")
    once(STORAGE, ".map(name=>({name,modifiedAtMs:lstatSync(join(container,name)).mtimeMs})),freeFraction=", ".map(name=>concurrentGenerationRowV1(container,name)),freeFraction=")
    once(STORAGE, "concurrentGenerationReferencedV1,concurrentLeasePortsV1,", "concurrentGenerationReferencedV1,concurrentGenerationRowV1,concurrentLeasePortsV1,")
    once(CONCURRENT_STORAGE, "/** 🧽️ Removes the stale scratch directories", '/** 🕰️ One removable directory: a generation without a ready receipt is unfinished and counts from the last change of the directory or of a direct entry of it. */\nexport function concurrentGenerationRowV1(container:string,name:string):Readonly<{name:string;modifiedAtMs:number;unfinished?:boolean}>{\n const path=join(container,name),unfinished=/^[a-f0-9]{20}$/u.test(name)&&!lstatSync(join(path,"bindings.json"),{throwIfNoEntry:false}),entries=unfinished?readdirSync(path).map(entry=>join(path,entry)):[];\n const modifiedAtMs=Math.max(...[path,...entries].map(entry=>lstatSync(entry).mtimeMs));\n return unfinished?{name,modifiedAtMs,unfinished}:{name,modifiedAtMs};\n}\n/** 🧽️ Removes the stale scratch directories')
    once(ORACLE, 'rows.append((since, row["name"], age, needed, is_rollback))', 'rows.append((since, row["name"], age, needed, is_rollback, row.get("unfinished", False) and age < policy["unfinishedMilliseconds"]))')
    once(ORACLE, 'due = [row for row in rows if row[2] >= row[3]]\n', 'short = "neededBytes" in case and "freeBytes" in case and case["freeBytes"] < case["neededBytes"]\n        ready = [row for row in rows if row[2] >= row[3]]\n        due = [row for row in ready if not row[5]] + [row for row in ready if row[5] and short]\n')
    once(ORACLE, 'for row in rows if row[2] < row[3]]', 'for row in rows if row[2] < row[3] or (row[5] and not short)]')
    rows = [{"name": "a" * 20, "modifiedAtMs": 1799999000000, "unfinished": True}, {"name": "b" * 20, "modifiedAtMs": 1799999000000}]
    base = {"nowMs": 1800000000000, "freeFraction": 0.1, "pointers": [], "rows": rows}
    extra = [{"name": "an unfinished generation younger than an hour stays under pressure", **base},
             {"name": "it goes last when the room is needed", **base, "freeBytes": 1, "neededBytes": 2147483648}]
    once(COLLECT_CASES, '\n ],\n "wait": [', "".join(",\n  " + json.dumps(case) for case in extra) + '\n ],\n "wait": [')


def planner():
    once(COLLECTION_SCHEMA, '"unfinishedPressureGraceSeconds": 600,', '"unfinishedPressureGraceSeconds": 3600,')
    for before, after in ((700, 3700), (599, 3599)):
        once(COLLECTION_CASES, f'"ageSeconds": {before}\n', f'"ageSeconds": {after}\n')


def floor():
    once(CORE, "freeBytes:number;admitted:boolean}>;", "floorBytes:number;freeBytes:number;admitted:boolean}>;")
    once(CORE, "hold its expected size plus the declared margin;", "hold its expected size plus the declared margin and still leave the floor;")
    once(CORE, "pointers:readonly ConcurrentPointerV1[];freeBytes:number}>):ConcurrentAdmissionV1{", "pointers:readonly ConcurrentPointerV1[];freeBytes:number;floorBytes:number}>):ConcurrentAdmissionV1{")
    once(CORE, 'throw Error("Measured free bytes required");\n return Object.freeze({neededBytes,requiredBytes,freeBytes:input.freeBytes,admitted:input.freeBytes>=requiredBytes});', 'throw Error("Measured free bytes required");\n if(!Number.isSafeInteger(input.floorBytes)||input.floorBytes<0)throw Error("Declared floor bytes required");\n return Object.freeze({neededBytes,requiredBytes,floorBytes:input.floorBytes,freeBytes:input.freeBytes,admitted:input.freeBytes-requiredBytes>=input.floorBytes});')
    once(CONCURRENT_STORAGE, "/** 🔗️ Tells whether any binding of a generation's ready receipt", "/** 🧱️ The bytes a build must leave free on the volume of `path`: the hard disk watermark of the build gate, with this machine's override. */\nexport async function concurrentFloorBytesV1(workspace:string,path:string,read:ConcurrentVolumeReaderV1=readConcurrentVolumeV1):Promise<number>{\n const{resolveDiskWatermarksV1}=await import(\"../../../../../🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts\"),{createDiskWatermarkOverrideReaderV1}=await import(\"../../../../../🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts\");\n const facts=await measureConcurrentVolumeV1(path,read);\n return resolveDiskWatermarksV1({platform:process.platform as \"darwin\"|\"linux\"|\"win32\",totalBytes:facts.blocks*facts.bsize,override:createDiskWatermarkOverrideReaderV1({workspace})().value}).hardBytes;\n}\n/** 🔗️ Tells whether any binding of a generation's ready receipt")
    once(STORAGE, 'measure=async()=>concurrentAdmissionV1({scope:"",pointers:readConcurrentPointersV1(store.root),freeBytes:await concurrentFreeBytesV1(store.root)});', 'floorBytes=await concurrentFloorBytesV1(workspace,store.root),measure=async()=>concurrentAdmissionV1({scope:"",pointers:readConcurrentPointersV1(store.root),freeBytes:await concurrentFreeBytesV1(store.root),floorBytes});')
    once(STORAGE, "neededBytes:pending.requiredBytes,stopAtNeededBytes:true},live);", "neededBytes:pending.requiredBytes+floorBytes,stopAtNeededBytes:true},live);")
    once(STORAGE, "neededBytes:verdict.requiredBytes,freeBytes:verdict.freeBytes}));", "neededBytes:verdict.requiredBytes+floorBytes,freeBytes:verdict.freeBytes}));")
    once(STORAGE, "const report=javascriptDependencyConcurrencyReportV1(control),first=concurrentAdmissionV1({scope,pointers:readConcurrentPointersV1(store.root),freeBytes:await concurrentFreeBytesV1(store.root)});", "const report=javascriptDependencyConcurrencyReportV1(control),floorBytes=await concurrentFloorBytesV1(workspace,store.root),first=concurrentAdmissionV1({scope,pointers:readConcurrentPointersV1(store.root),freeBytes:await concurrentFreeBytesV1(store.root),floorBytes});")
    once(STORAGE, "scope,neededBytes:first.requiredBytes,freeBytes:first.freeBytes}));", "scope,neededBytes:first.requiredBytes+floorBytes,freeBytes:first.freeBytes}));")
    once(STORAGE, "{neededBytes:first.requiredBytes,stopAtNeededBytes:true});", "{neededBytes:first.requiredBytes+floorBytes,stopAtNeededBytes:true});")
    once(STORAGE, "const second=concurrentAdmissionV1({scope,pointers:readConcurrentPointersV1(store.root),freeBytes:await concurrentFreeBytesV1(store.root)});", "const second=concurrentAdmissionV1({scope,pointers:readConcurrentPointersV1(store.root),freeBytes:await concurrentFreeBytesV1(store.root),floorBytes});")
    once(STORAGE, 'event:"refused",scope,neededBytes:second.requiredBytes,', 'event:"refused",scope,neededBytes:second.requiredBytes+floorBytes,')
    once(STORAGE, "const values={needed:Math.ceil(second.requiredBytes/1048576),free:Math.floor(second.freeBytes/1048576)};", "const values={scope,required:Math.ceil(second.requiredBytes/1048576),free:Math.floor(second.freeBytes/1048576),floor:Math.ceil(floorBytes/1048576)};")
    once(STORAGE, 'scope,neededBytes:second.requiredBytes,freeBytes:second.freeBytes,en:', 'scope,neededBytes:second.requiredBytes+floorBytes,freeBytes:second.freeBytes,en:')
    once(STORAGE, "concurrentFreeBytesV1,concurrentFreeFractionV1,", "concurrentFloorBytesV1,concurrentFreeBytesV1,concurrentFreeFractionV1,")
    once(STORAGE, "import {javascriptDependencyPublicationStepsV1,", "import {javascriptDependencyLaterV1,javascriptDependencyPublicationStepsV1,")
    lines = read(TEXT_SCHEMA).split("\n")
    marks = [i for i, line in enumerate(lines) if line.lstrip().startswith('"admissionRefused":')]
    if len(marks) != 2:
        sys.exit(f"text schema: expected 2 refusals, found {len(marks)}")
    for language, index in zip(("en", "de"), marks):
        indent = lines[index][: len(lines[index]) - len(lines[index].lstrip())]
        lines[index] = f'{indent}"admissionRefused": {json.dumps(REFUSED[language], ensure_ascii=False)},'
    files[TEXT_SCHEMA] = "\n".join(lines)
    once(REGISTRY, '    "provisionFailed": {', '    "dependenciesHeld": {\n' + f'      "en": {json.dumps(HELD["en"])},\n      "de": {json.dumps(HELD["de"], ensure_ascii=False)}\n' + '    },\n    "provisionFailed": {')
    once(REGISTRY_SCHEMA, '"provisioningRunning", "unknownCommand"]', '"provisioningRunning", "dependenciesHeld", "unknownCommand"]')
    once(REGISTRY_SCHEMA, '        "provisioning": {', '        "dependenciesHeld": { "$ref": "#/definitions/LocalizedText" },\n        "provisioning": {')
    once(PROVISION, 'root, "dependencies", provisionEnvironmentV1(environment), signal);', 'root, "dependencies", { ...provisionEnvironmentV1(environment), SEMIO_DEPENDENCY_GATE: "1" }, signal);')
    once(COMMAND, "  let ensure=false;\n  await withCommand(", "  let ensure=false;\n  try{await withCommand(")
    once(COMMAND, "  });\n  if(ensure)await ensureMissingPythonV1(", "  });}catch(error){\n   const later=javascriptDependencyLaterV1(error);\n   if(later===undefined||process.env.SEMIO_DEPENDENCY_GATE)throw error;\n   console.error(later);return;\n  }\n  if(ensure)await ensureMissingPythonV1(")
    once(COMMAND, 'import{join}from"node:path";\n', 'import{join}from"node:path";\nimport{javascriptDependencyLaterV1}from"../../../⚡️caching/🚀️bootstrap/📦️dependencies/🪜️pacing/🟦️.ts";\n')
    tests = DEPENDENCIES + "🚦️concurrent/🧪️tests/🟦️.ts"
    once(tests, "core.concurrentAdmissionV1({scope:row.scope,freeBytes:row.freeBytes,", "core.concurrentAdmissionV1({scope:row.scope,freeBytes:row.freeBytes,floorBytes:row.floorBytes,")
    once(tests, "requiredBytes:expectedAdmission[index].require", "floorBytes:row.floorBytes,requiredBytes:expectedAdmission[index].require")
    once(tests, "pointers:[],freeBytes:protocol.admission.defaultGenerationBytes}).admitted", "pointers:[],floorBytes:0,freeBytes:protocol.admission.defaultGenerationBytes}).admitted")
    once(tests, "pointers:[],freeBytes:Math.ceil(", "pointers:[],floorBytes:0,freeBytes:Math.ceil(")
    once(tests, 'pointers:[],freeBytes:-1})).toThrow("Measured free bytes");', 'pointers:[],floorBytes:0,freeBytes:-1})).toThrow("Measured free bytes");\n expect(()=>core.concurrentAdmissionV1({scope:".",pointers:[],floorBytes:-1,freeBytes:0})).toThrow("Declared floor bytes");')
    once(tests, "const values={needed:1177,free:812};", 'const values={scope:".",needed:1177,required:1177,floor:13824,free:812};')
    once(tests, 'expect(de).toContain("Abhängigkeits-Image");', 'expect(de).toContain("Abhängigkeits-Bereich");')
    once(tests, 'for(const text of [en,de,...reclaim]){', 'for(const text of [en,de])expect(text).toContain("13824");\n for(const text of [en,de,...reclaim]){')
    once(ORACLE, '"freeBytes": case["freeBytes"], "admitted": case["freeBytes"] >= required})', '"freeBytes": case["freeBytes"], "admitted": case["freeBytes"] - required >= case["floorBytes"]})')
    text = read(COLLECT_CASES)
    head = text.index('"admission": [')
    tail = text.index("\n ]", head)
    block = re.sub(r'"freeBytes":', '"floorBytes":0,"freeBytes":', text[head:tail])
    one = 1073741824
    for name, free in (("exactly the floor stays free", 2000000000 + 1234803098), ("one byte into the floor is refused", 2000000000 + 1234803097), ("the scope fits but the floor would not", 1234803098), ("below the floor already", 1999999999)):
        block += ",\n  " + json.dumps({"name": name, "scope": ".", "floorBytes": 2000000000, "freeBytes": free, "pointers": [{"scope": ".", "bytes": one}]})
    files[COLLECT_CASES] = text[:head] + block + text[tail:]

    gate = LIBRARY + "🎛️commands/🗂️registry/🧪️tests/🟦️.ts"
    once(gate, 'toEqual(["PATH", "SEMIO_LANGUAGE"]);', 'toEqual(["PATH", "SEMIO_LANGUAGE", "SEMIO_DEPENDENCY_GATE"]);')

def reshare():
    install = LIBRARY + "⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts"
    once(install, " progress?:(row:FleetInstallProgressV1)=>void|Promise<void>;\n", " progress?:(row:FleetInstallProgressV1)=>void|Promise<void>;\n unpacked?:(unit:string)=>Promise<void>;\n")
    once(install, "target:string,check:()=>void):Promise<void>{\n await poolV1(", "target:string,check:()=>void,unpacked?:(unit:string)=>Promise<void>):Promise<void>{\n await poolV1(")
    once(install, 'throw refuseCachingV1("invalid","bootstrap.a-pack-blob-does-not-match-its");\n  }finally{', 'throw refuseCachingV1("invalid","bootstrap.a-pack-blob-does-not-match-its");\n   await unpacked?.(unit.path);\n  }finally{')
    once(install, "await extractFleetPackUnitsV1(directory,index.units,request.directory,request.check);", "await extractFleetPackUnitsV1(directory,index.units,request.directory,request.check,request.unpacked);")
    once(STORAGE, "remove:async(path:string)=>{input.check();await removeJavascriptDependencyTreeV1(path,async()=>{input.check();});},installed:input.installed,", "remove:async(path:string)=>{input.check();await removeJavascriptDependencyTreeV1(path,async()=>{input.check();});},installed:input.installed,...((installSchema.$defs.ProducerRecipeProtocol.const.backends as Readonly<Record<string,string>>)[process.platform]===reshareProtocolV1.backend?{unpacked:async(unit:string)=>{await reshareRestoredUnitV1(row.plan.directory,unit,reshareDonorsV1(row.plan.directory),input.check);}}:{}),")
    once(STORAGE, "import {javascriptDependencyLaterV1,", 'import {reshareDonorsV1,reshareProtocolV1,reshareRestoredUnitV1} from "../🫂️reshare/🟦️.ts";\nimport {javascriptDependencyLaterV1,')

def measured():
    path = LIBRARY + "⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🧪️tests/🟦️.ts"
    files[path] = read(path) + SHARING_TEST


def adapt():
    work = DEPENDENCIES + "💾️storage/🧪️tests/📏️work/🟦️.ts"
    once(work, '"javascriptDependencyAnchorKeptV1",compiled+', '"javascriptDependencyAnchorKeptV1","withArtifactRelativeFreshRosterV1",compiled+')
    once(work, "createHash,join,javascriptDependencyAnchorKeptV1);", "createHash,join,javascriptDependencyAnchorKeptV1,(body:()=>Promise<unknown>)=>body());")
    seeded = DEPENDENCIES + "💾️storage/🧪️tests/🌱️seeded/🟦️.ts"
    text = read(seeded)
    text = text.replace('concurrentGenerationReferencedV1},{selectObsolete', 'concurrentGenerationReferencedV1,concurrentGenerationRowV1},{selectObsolete').replace("{concurrentGenerationReferencedV1}=await import", "{concurrentGenerationReferencedV1,concurrentGenerationRowV1}=await import")
    text = text.replace("concurrentGenerationReferencedV1,readSingletonManifestV1", "concurrentGenerationReferencedV1,concurrentGenerationRowV1,readSingletonManifestV1")
    text = text.replace("concurrentGenerationReferencedV1:(_container:string,name:string)=>name===linked,", "concurrentGenerationReferencedV1:(_container:string,name:string)=>name===linked,concurrentGenerationRowV1:(folder:string,name:string)=>({name,modifiedAtMs:fs.lstatSync(path.join(folder,name)).mtimeMs}),")
    text = text.replace("concurrentFreeBytesV1:async()=>", "concurrentFloorBytesV1:async()=>0,concurrentFreeBytesV1:async()=>")
    files[seeded] = text
    resume = DEPENDENCIES + "🪞️adopt/🧪️tests/♻️resume/🟦️.ts"
    once(resume, "const ports={edgeProgress:", "const ports={announceJavascriptDependencyV1:async()=>undefined,edgeProgress:")
    gateway_cases = GATEWAY.rsplit("/", 1)[0] + "/🧪️tests/🔣️.json"
    text, count = re.subn(r'("capabilities": \{\n(\s*))("tools": \{\n\s*"listChanged": true\n\s*\},\n\s*"resources": \{)', r'\1"logging": {},\n\2\3', read(gateway_cases))
    if not count:
        sys.exit("gateway cases: no announced capabilities found")
    json.loads(text)
    files[gateway_cases] = text


def seal():
    tail = 'await new NativeDependenciesScript(root,root,invocation).runWithControl(["python"],actual,true);}),\n  );\n'
    once(COMMAND, tail, tail + '  if(ensure){const{currentDependencyStampV1,sealDependencyStampV1}=await import("../../../🎛️commands/🗂️registry/🥾️provision/🧷️stamp/🟦️.ts"),current=currentDependencyStampV1(root);if(current)await sealDependencyStampV1(root,current.key);}\n')


storage(), texts(), mcp(), gateway(), custody(), retention(), planner(), adapt(), seal(), floor(), reshare(), measured()
for path in (TEXT_SCHEMA, REGISTRY, REGISTRY_SCHEMA, COLLECT_CASES, COLLECTION_SCHEMA, COLLECTION_CASES):
    json.loads(files[path])
for source in sorted((HERE / "files").rglob("*")):
    if source.is_file() and "__pycache__" not in source.parts:
        files[DEPENDENCIES + str(source.relative_to(HERE / "files"))] = source.read_text()
for source in sorted((HERE / "files-library").rglob("*")):
    if source.is_file():
        files[LIBRARY + str(source.relative_to(HERE / "files-library"))] = source.read_text()

for case in json.loads((HERE / "cases.json").read_text())["cases"]:
    def table(node):
        if isinstance(node, dict):
            if isinstance(node.get("en"), dict) and "budgetTooSmall" in node["en"]:
                return node
            return next((found for found in map(table, node.values()) if found), None)
    rendered = table(json.loads(files[TEXT_SCHEMA]))[case["language"]][case["text"]]
    for key, value in case["values"].items():
        rendered = rendered.replace("{" + key + "}", str(value))
    if rendered != case["expected"]:
        sys.exit(f"{case['id']}: {rendered!r}")

apply = "--apply" in sys.argv
for number, (path, text) in enumerate(sorted(files.items(), key=lambda row: (ROOT / row[0]).exists())):
    target = ROOT / path if apply else HERE / "staged" / f"{number:02d}-{pathlib.Path(path).name}"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text)
if (ROOT / DEAD).exists():
    print("left in place, for its owner to remove (no caller): " + DEAD)
print(f"{len(files)} files {'written' if apply else 'checked, copies in staged/'}")
