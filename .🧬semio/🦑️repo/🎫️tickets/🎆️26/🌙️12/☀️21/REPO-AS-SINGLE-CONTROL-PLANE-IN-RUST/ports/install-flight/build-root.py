import difflib, os, sys

M = "🧰️framework/🛍️products/🦑️repo/🔨️modules"
C = M + "/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts"
P = "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"
R = M + "/💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts"
S = M + "/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts"
W = M + "/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs"


STATE = {}


def current(path):
    if path not in STATE:
        STATE[path] = open(path).read() if os.path.exists(path) else ""
    return STATE[path]


def patch(out, changes, created={}):
    text = []
    for path, edits in changes.items():
        before = current(path)
        after = before
        for old, new, count in edits:
            if count == -1:
                assert old in after, (path, old[:60])
                after = after.replace(old, new, 1)
            else:
                assert after.count(old) == count, (path, old[:60], after.count(old))
                after = after.replace(old, new)
        STATE[path] = after
        text += difflib.unified_diff(before.splitlines(True), after.splitlines(True), "a/" + path, "b/" + path)
    for path, content in created.items():
        assert not os.path.exists(path), path
        STATE[path] = content
        text += difflib.unified_diff([], content.splitlines(True), "/dev/null", "b/" + path)
    open(sys.argv[1] + "/" + out, "w").write("".join(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in text))


patch("build-root-wiring.patch", {
    P: [
        ('checkoutSnapshotIdV1(row.digest)===id&&', '(checkoutSnapshotIdV1(row.digest)===id||checkoutBuildRootNameV1(id))&&', 1),
        ('basename(root)===checkoutSnapshotIdV1(digest))', '(basename(root)===checkoutSnapshotIdV1(digest)||checkoutBuildRootNameV1(basename(root))))', 1),
        ('  if(!snapshotIdPattern.test(entry.name))continue;\n', '  if(!snapshotIdPattern.test(entry.name)||checkoutBuildRootNameV1(entry.name))continue;\n', 1),
        ('export type {CheckoutSettlerV1}', 'import {checkoutBuildRootNameV1} from "./🪞️build-root/🏷️name/🟦️.ts";\nexport type {CheckoutSettlerV1}', 1),
    ],
    C: [
        ('import {dirname,join,resolve} from "node:path";\n', 'import {basename,dirname,join,resolve} from "node:path";\nimport {checkoutBuildRootNameV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🏷️name/🟦️.ts";\n', 1),
        ('...sourceCutDigest===undefined?{}:{sourceCutDigest,sourceRoot}}', '...compilerProductSourceV1(sourceCutDigest,sourceRoot)}', 2),
        ('export async function requireHeldSourceCutV1(', '/** 🛤️ The source part of a product lane key: in the fixed build root the path alone, so every state of the tree builds in one lane. */\nconst compilerProductSourceV1=(sourceCutDigest:string|undefined,sourceRoot:string|undefined)=>sourceCutDigest===undefined?{}:checkoutBuildRootNameV1(basename(sourceRoot!))?{sourceRoot}:{sourceCutDigest,sourceRoot};\n\nexport async function requireHeldSourceCutV1(', 1),
    ],
    R: [
        (' const prior=priorRepoReleaseForSourceVerificationV1();\n   const source=', ' const prior=priorRepoReleaseForSourceVerificationV1();\n  const built=(cut:SourceCut)=>withCheckoutBuildRootV1(cut,{signal:control.signal,say:line=>console.log(line)},root=>produceFrozenRepoReleaseV1(options,root,prior));\n   const source=', 1),
        ('    await produceFrozenRepoReleaseV1(options,{...snapshot,state},prior);\n', '    await built({...snapshot,state});\n', 1),
        (' if(!await compilerPartitionUsableV1(options)){await produceFrozenRepoReleaseV1(options,await prepareFrozenRepoReleaseCutV1(options,prior,true),prior,true);return;}\n', ' const built=(cut:SourceCut,native=false)=>withCheckoutBuildRootV1(cut,{signal:options.control.signal,say:line=>console.log(line)},root=>produceFrozenRepoReleaseV1(options,root,prior,native));\n if(!await compilerPartitionUsableV1(options)){await built(await prepareFrozenRepoReleaseCutV1(options,prior,true),true);return;}\n', 1),
        ('  await produceFrozenRepoReleaseV1(options,cut,prior);\n }catch', '  await built(cut);\n }catch', 1),
        ('  await produceFrozenRepoReleaseV1(options,cut??await prepareFrozenRepoReleaseCutV1(options,prior,true),prior,true);\n', '  await built(cut??await prepareFrozenRepoReleaseCutV1(options,prior,true),true);\n', 1),
        ('import {nativeRepoPublicationV1}', 'import {withCheckoutBuildRootV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🪞️build-root/🟦️.ts";\nimport {nativeRepoPublicationV1}', 1),
    ],
})

patch("promotion-busy.patch", {S: [("const retryBusy=currentCommand&&sealedAdoptionEnvironmentV1(environment,policy)!==undefined&&!automaticReinstallV1(argv,environment);", "const retryBusy=currentCommand&&!automaticReinstallV1(argv,environment);", 1)]})

SEALED = M + "/📚️library/🏗️build/🏛️sealed"
BUSY = SEALED + "/🧪️tests/🚦️trampoline/busy-promotion.json"
rows = current(BUSY)
live = rows[rows.index('"live source refuses busy without retry"'):]
patch("promotion-busy-test.patch", {BUSY: [(live, live.replace('refuses busy without retry', 'waits for a busy promotion too').replace('"retry": false', '"retry": true').replace('"calls": 1', '"calls": 2'), 1)]})

patch("seal-valid.patch", {
    SEALED + "/🟦️.ts": [
        ("environment:Readonly<Record<string,string|undefined>>,session?:SealedDriftSessionV1):boolean{\n return receipt?.exactSource===true", "environment:Readonly<Record<string,string|undefined>>,session?:SealedDriftSessionV1,sinceMs?:number):boolean{\n return receipt?.exactSource===true", 1),
        ("  &&sealedTreeDriftV1(workspace,receipt.tree,policy,environment,session).fresh;\n}", "  &&(sinceMs!==undefined&&receipt.capturedAtMs>=sinceMs||sealedTreeDriftV1(workspace,receipt.tree,policy,environment,session).fresh);\n}", 1),
    ],
    SEALED + "/📤️promotion/🟦️.ts": [
        ("dependencies.current===true?sealedExactSourceV1(workspace,value?.receipt,policy,environment):", "dependencies.current===true?sealedExactSourceV1(workspace,value?.receipt,policy,environment,undefined,commandStartedMs):", 1),
        ("   if(changed.length===0&&attempt===policy.captureRounds){stable=true;break;}\n", "   if(changed.length===0&&attempt===policy.captureRounds&&(dependencies.current!==true||moving.length===emptyJsonPathsV1(candidate.snapshot.files).length)){stable=true;break;}\n", 1),
        ("if(dependencies.current===true&&(!tree||!sealedTreeDriftV1(workspace,tree,policy,environment).fresh)){", "if(dependencies.current===true&&!tree){", 1),
    ],
    SEALED + "/🚦️trampoline/🟦️.ts": [
        ("held.digest),policy,environment,session));", "held.digest),policy,environment,session,startedAtMs));", 1),
    ],
    SEALED + "/🧪️tests/✅️verified-capture/🟦️.ts": [
        ("current:true,now:()=>Date.now()+10_000});\n expect(drifted.status)", "current:true,now:()=>Date.now()+100_000});\n expect(drifted.status)", 1),
    ],
}, {
    SEALED + "/🧪️tests/run-seal.test.ts": '''import {expect,test} from "bun:test";
import {sealedExactSourceV1,sealedPolicyV1,type SealedReceiptV1} from "../🟦️.ts";
import cases from "./run-seal.json" with {type:"json"};

test("a seal captured for the running command stays exact however the tree moves; an older one does not",()=>{
 const policy={...sealedPolicyV1,stampedFiles:[]};
 for(const row of cases){
  const receipt={exactSource:true,capturedAtMs:row.captured,tree:{files:[["gone/never-there.ts","0".repeat(64),"0:0"]],directories:[],listings:[],absent:[]}} as unknown as SealedReceiptV1;
  expect(sealedExactSourceV1(process.cwd(),receipt,policy,{},undefined,row.since??undefined),row.name).toBe(row.exact);
 }
});
''',
    SEALED + "/🧪️tests/run-seal.json": '''[
  {"name": "captured after the command began", "captured": 12, "since": 10, "exact": true},
  {"name": "captured at its start", "captured": 10, "since": 10, "exact": true},
  {"name": "captured before the command", "captured": 9, "since": 10, "exact": false},
  {"name": "no command bound", "captured": 12, "since": null, "exact": false}
]
''',
})

GROUP = SEALED + "/🚦️trampoline/🧲️group/🟦️.ts"
patch("one-walk.patch", {GROUP: [
    (" const session=createNxAuthorizerReadSessionV1();\n return{session,release:()=>{session.files.clear();session.directories.clear();session.listings.clear();session.kinds.clear();}};", " const session={...createNxAuthorizerReadSessionV1(),directories:shared.directories,listings:shared.listings,kinds:shared.kinds};\n return{session,release:()=>{session.files.clear();}};", 1),
    ("a fresh one while it runs segmented (one entry at a time, the cache of its reads released as soon as it is done, so the footprint follows one entry and not the whole group;", "while it runs segmented one with file bytes of its own, released as soon as the entry is done, over the same walk (the directories, listings and kinds of the round, so the tree is walked once;", 1),
]})

RESUME = M + "/💻️client/🔌️mcp/🔨️build/📦️release/🔁️resume"
TESTS = RESUME + "/🧪️tests"
patch("resume-build.patch", {R: [
    (" const compile=():Promise<void>=>withFrozenReleaseSourceLaneV1(", " const retained=releaseBuildDirectoryV1(cut.state,cut.digest);\n const publish=async(facts:ReleaseFacts,sources:readonly string[]|undefined):Promise<void>=>{\n  await stageFrozenRepoReleaseV1({cut,facts,source:join(retained,name),dispatcherSource:join(retained,dispatcherName),destination:dirname(binary),owner,leaseDirectory,control,...prior?{verification:{invocation,prior}}:{}});\n  await recordReleaseInputsV1({root:cut.root,binary,receipt:join(dirname(binary),receiptName),sources:async()=>{if(sources===undefined)throw Error(\"build script outputs unreadable\");return sources;},say:line=>console.log(line)});\n  await rm(retained,{recursive:true,force:true});\n };\n const compileCargo=():Promise<void>=>withFrozenReleaseSourceLaneV1(", 1),
    ("  const retained=await mkdtemp(join(cut.state,\"rp-\"));\n  try{\n   let facts:ReleaseFacts|undefined,sources:", "  await rm(retained,{recursive:true,force:true});\n  await mkdir(retained);\n   let facts:ReleaseFacts|undefined,sources:", 1),
    ("   await stageFrozenRepoReleaseV1({cut,facts,source:join(retained,name),dispatcherSource:join(retained,dispatcherName),destination:dirname(binary),owner,leaseDirectory,control,...prior?{verification:{invocation,prior}}:{}});\n   await recordReleaseInputsV1({root:cut.root,binary,receipt:join(dirname(binary),receiptName),sources:async()=>{if(sources===undefined)throw Error(\"build script outputs unreadable\");return sources;},say:line=>console.log(line)});\n  }finally{await rm(retained,{recursive:true,force:true});}\n });\n", "   await keepReleaseBuildV1(retained,facts,sources);\n   await publish(facts,sources);\n });\n const compile=async():Promise<void>=>{\n  const kept=await retainedReleaseBuildV1<ReleaseFacts>(retained,cut.digest,path=>nativeRepoExecutableEvidenceV1(path,()=>checkResourceLeaseControl(control),process.platform));\n  if(!kept)return compileCargo();\n  console.log(releaseBuildResumedV1(cut.digest));\n  await publish(kept.facts,kept.sources);\n };\n", 1),
    ('import {withCheckoutBuildRootV1}', 'import {keepReleaseBuildV1,releaseBuildDirectoryV1,releaseBuildResumedV1,retainedReleaseBuildV1} from "./🔁️resume/🟦️.ts";\nimport {withCheckoutBuildRootV1}', 1),
]}, {
    RESUME + "/🟦️.ts": '''import {mkdir,readdir,readFile,rename,rm,writeFile} from "node:fs/promises";
import {basename,dirname,join} from "node:path";

type Artifact=Readonly<{name:string;sha256:string;bytes:number}>;
type Facts=Readonly<{source:string;binary:Artifact;dispatcher?:Artifact}>;
const record="built.json",prefix="release-built-";

/** 📁️ Where the finished executables of the recorded state `digest` wait until they are staged. */
export const releaseBuildDirectoryV1=(state:string,digest:string):string=>join(state,prefix+digest.slice(0,12));

export const releaseBuildResumedV1=(digest:string):string=>`[repo] The build of source ${digest.slice(0,12)} is finished; repeating only the steps after it / Der Build des Stands ${digest.slice(0,12)} ist fertig; nur die Schritte danach werden wiederholt`;

/** 📝️ Records a finished build so that a failure in a later step does not cost the build again. */
export async function keepReleaseBuildV1(directory:string,facts:Facts,sources:readonly string[]|undefined):Promise<void>{
 await mkdir(directory,{recursive:true});
 for(const name of await readdir(dirname(directory)))if(name.startsWith(prefix)&&name!==basename(directory))await rm(join(dirname(directory),name),{recursive:true,force:true});
 await writeFile(join(directory,record+".next"),JSON.stringify({version:1,facts,sources:sources??null}));
 await rename(join(directory,record+".next"),join(directory,record));
}

/** 🔁️ The finished build of `digest` in `directory`, only while every executable still has the recorded bytes.
 * @see ./🧪️tests/🔣️.json */
export async function retainedReleaseBuildV1<F extends Facts>(directory:string,digest:string,evidence:(path:string)=>Readonly<{digest:string;bytes:number}>):Promise<Readonly<{facts:F;sources:readonly string[]|undefined}>|undefined>{
 try{
  const row=JSON.parse(await readFile(join(directory,record),"utf8")) as {version:number;facts:F;sources:string[]|null};
  if(row.version!==1||row.facts.source!==digest)return undefined;
  for(const artifact of [row.facts.binary,...row.facts.dispatcher?[row.facts.dispatcher]:[]]){
   const seen=evidence(join(directory,artifact.name));
   if(seen.digest!==artifact.sha256||seen.bytes!==artifact.bytes)return undefined;
  }
  return {facts:row.facts,sources:row.sources??undefined};
 }catch{return undefined;}
}
''',
    TESTS + "/🔣️.json": '''{"cases": [
  {"name": "finished and unchanged", "digest": "aaaaaaaaaaaaaaaa", "content": "binary", "resumes": true},
  {"name": "another recorded state", "digest": "bbbbbbbbbbbbbbbb", "content": "binary", "resumes": false},
  {"name": "executable changed", "digest": "aaaaaaaaaaaaaaaa", "content": "other", "resumes": false},
  {"name": "executable gone", "digest": "aaaaaaaaaaaaaaaa", "content": null, "resumes": false}
]}
''',
    TESTS + "/🟦️.ts": '''import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {keepReleaseBuildV1,retainedReleaseBuildV1} from "../🟦️.ts";
import shared from "./🔣️.json" with {type:"json"};

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const evidence=(path:string)=>{const bytes=readFileSync(path);return{digest:sha(bytes.toString()),bytes:bytes.length};};

for(const row of shared.cases)test(row.name,async()=>{
 const base=mkdtempSync(join(tmpdir(),"resume-")),directory=join(base,"release-built-aaaaaaaaaaaa");
 try{
  await keepReleaseBuildV1(directory,{source:"aaaaaaaaaaaaaaaa",binary:{name:"repo",sha256:sha("binary"),bytes:6}},["a.rs"]);
  if(row.content!==null)writeFileSync(join(directory,"repo"),row.content);
  const kept=await retainedReleaseBuildV1(directory,row.digest,evidence);
  expect(kept!==undefined).toBe(row.resumes);
  if(kept)expect(kept.sources).toEqual(["a.rs"]);
 }finally{rmSync(base,{recursive:true,force:true});}
});
''',
})

ADMISSION = M + "/📚️library/🏗️build/⌨️command/🛂️admission"
CARGO = ADMISSION + "/📦️packages/🦀️rust/Cargo.toml"
start = current("Cargo.lock").index('name = "semio-framework-repo-cli-build-request"')
block = current("Cargo.lock")[start:]
block = block[:block.index("\n]\n") + 3]
names = block.split("dependencies = [\n", 1)[1].splitlines(True)[:-1]
ordered = sorted(names + [' "semio-framework-repo-outcome",\n'], key=lambda line: line.strip().strip('",'))
patch("retry-reason.patch", {
    CARGO: [("semio-framework-repo-launcher-workspaces = ", 'semio-framework-repo-outcome = { path = "../../../../../../⌨️cli/🚥️outcome/📦️packages/🦀️rust" }\nsemio-framework-repo-launcher-workspaces = ', 1)],
    "Cargo.lock": [(block, block.replace("".join(names), "".join(ordered)), 1)],
    W: [
        ('const TRANSIENT: &str = "The repo install ended transiently ({status}: preempted for memory or stopped by a signal); running it again in {seconds} s ({attempt} of {maximum}). / Die Installation von repo endete vorübergehend ({status}: für Speicher verdrängt oder durch ein Signal gestoppt); sie läuft in {seconds} s erneut ({attempt} von {maximum}).";', 'const TRANSIENT: &str = "The repo install ended {outcome} ({status}; cause: {cause}); running it again in {seconds} s ({attempt} of {maximum}). / Die Installation von repo endete mit {outcome} ({status}; Ursache: {cause}); sie läuft in {seconds} s erneut ({attempt} von {maximum}).";', 1),
        ('install_note(log, &TRANSIENT.replace("{status}", &status.to_string())', 'install_note(log, &TRANSIENT.replace("{outcome}", semio_framework_repo_outcome::Outcome::of_status(status).key()).replace("{cause}", cause(&output)).replace("{status}", &status.to_string())', 1),
        ("/// ⏳ The pause before the next run", "/// 🔎 What an ended install child says ended it: its last line that names an exit or says nothing ran, else its last line.\npub(super) fn cause(output: &str) -> &str {\n    let mut lines = output.lines().rev().map(str::trim).filter(|line| !line.is_empty());\n    let last = lines.clone().next().unwrap_or(\"-\");\n    lines.find(|line| line.contains(\"nothing ran\") || line.contains(\"(exit \")).unwrap_or(last)\n}\n\n/// ⏳ The pause before the next run", 1),
        ("    #[test]\n", "    #[test]\n    fn the_cause_of_a_repeat_is_what_the_child_said() {\n        let refused = \"[implementation] x; nothing ran (exit 75). Wait.\\nRun 1 ended with exit code 75: log\\n\";\n        assert_eq!(super::cause(refused), \"[implementation] x; nothing ran (exit 75). Wait.\");\n        assert_eq!(super::cause(\"building\\nstopped\\n\\n\"), \"stopped\");\n        assert_eq!(super::cause(\"\"), \"-\");\n    }\n\n    #[test]\n", -1),
    ],
})

PROMOTION = SEALED + "/📤️promotion/🟦️.ts"
TRAMPOLINE = SEALED + "/🚦️trampoline/🟦️.ts"
AGAIN = "if(!tree){if(dependencies.current===true&&attempt<rounds){await sleep(Math.max(1,policy.settleMilliseconds),signal);continue;}stable=true;break;}"
patch("current-capture.patch", {
    SEALED + "/🔁️promoter/🟦️.ts": [
        (" const capture=async(stop:AbortSignal,", " let reads=0;\n const capture=async(stop:AbortSignal,", 1),
        ("captured=await(options.generation===undefined?read():", "captured=await(options.generation===undefined||options.current===true&&reads++>0?read():", 1),
    ],
    PROMOTION: [
        ("if(dependencies.generation!==true){const moved=stillMoved(workspace,tree,candidate.snapshot,begun),", "const verified=dependencies.generation!==true||dependencies.current===true,since=dependencies.generation===true?dependencies.generationStartedMs??begun:begun;\n   if(verified){const moved=stillMoved(workspace,tree,candidate.snapshot,since),", 1),
        ("const changed=dependencies.generation===true?[]:stillMoved(workspace,tree,candidate.snapshot,begun);", "const changed=verified?stillMoved(workspace,tree,candidate.snapshot,since):[];", 1),
        ("   if(!tree){stable=true;break;}\n", "   " + AGAIN + "\n", 1),
        ("if(!tree){stable=true;break;}}}\n", AGAIN + "}}\n", 1),
        ('if(dependencies.current===true&&tree===null)return block([{path:"(capture)",', 'if(dependencies.current===true&&tree===null)return block([{path:missingFileV1(workspace,candidate.snapshot.files)??moving[0]??"(capture)",', 1),
        ("strictParseRowsV1(candidate.snapshot.root,fresher,{", "strictParseRowsV1(candidate.snapshot.root,strictUnparsedV1(fresher),{", 1),
        ("syntaxMilliseconds=now()-parsed;if(strict.failure)", "syntaxMilliseconds=now()-parsed;if(!strict.failure)rememberStrictV1(fresher,strict.rows);if(strict.failure)", 1),
        ("const promotionRetryV1:unique symbol", "/** 🔎️ The first captured file the live tree no longer holds. */\nexport const missingFileV1=(workspace:string,files:readonly Readonly<{path:string}>[]):string|undefined=>files.find(file=>!existsSync(join(resolve(workspace),...file.path.split(\"/\"))))?.path;\nconst strictlyParsedV1=new Set<string>(),strictKeyV1=(file:Readonly<{path:string;sha256:string}>)=>file.path+\"\\0\"+file.sha256;\n/** 🧠️ The files no entry of this process has parsed yet with these bytes: the entries of one start share most of their closure. */\nexport const strictUnparsedV1=<F extends Readonly<{path:string;sha256:string}>>(files:readonly F[]):F[]=>files.filter(file=>!strictlyParsedV1.has(strictKeyV1(file)));\nexport function rememberStrictV1(files:readonly Readonly<{path:string;sha256:string}>[],refused:readonly Readonly<{path:string}>[]):void{\n const bad=new Set(refused.map(row=>row.path));\n for(const file of files)if(!bad.has(file.path))strictlyParsedV1.add(strictKeyV1(file));\n}\nconst promotionRetryV1:unique symbol", 1),
    ],
    TRAMPOLINE: [
        (" if(currentCommand&&!inheritedGroup&&promotionAccepted){\n  const session", " if(currentCommand&&!inheritedGroup){\n  const session", 1),
        ('   promotionAccepted=false;failedEntry??=bad?.entry??entry;failedStatus="unstable";failedReason??=sealedTextV1(languages,"currentExactSource",{},policy);\n  }\n', '   if(promotionAccepted){failedEntry??=bad?.entry??entry;failedStatus="unstable";failedReason??=sealedTextV1(languages,"currentExactSource",{},policy);}\n   promotionAccepted=false;\n  }else if(stageReason===undefined){promotionAccepted=true;failedEntry=undefined;failedReason=undefined;}\n', 1),
    ],
}, {
    SEALED + "/🧪️tests/old-error.test.ts": '''import {expect,spyOn,test} from "bun:test";
import {existsSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {sealedEntryOfV1} from "../🟦️.ts";
import {resolveSealedImplementationV1} from "../📤️promotion/🟦️.ts";
import {startImplementationV1} from "../🚦️trampoline/🟦️.ts";
import {fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1} from "./🧫️fixtures/🟦️.ts";

const install=async(sealsBeforeFailing:boolean)=>{
 const root=makeFixtureWorkspaceV1("A"),marker=join(root,"launched.txt"),entryFile=join(root,fixtureEntryV1),exit=process.exitCode;
 const source=readFileSync(entryFile,"utf8").replace('import{writeSync}from"node:fs"','import{writeSync,writeFileSync}from"node:fs"').replace('console.log("DOOR "+v','if(process.env.FIXTURE_LAUNCHED)writeFileSync(process.env.FIXTURE_LAUNCHED,"yes");console.log("DOOR "+v');
 writeFileSync(entryFile,source);
 let written="";const spy=spyOn(process.stderr,"write").mockImplementation(((text:string|Uint8Array)=>{written+=String(text);return true;}) as never);
 try{
  process.exitCode=0;
  await startImplementationV1(root,["repo","run","repo-mcp:install"],{SEMIO_REPO_SEAL:"sealed",SEMIO_REPO_INSTALL_SOURCE:"green",FIXTURE_LAUNCHED:marker},{entry:fixtureEntryV1,policy:testPolicyV1,promotionCapacity:(env,_say,signal,work)=>work(env,signal??new AbortController().signal),promote:async()=>{if(sealsBeforeFailing)await resolveSealedImplementationV1(root,sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1,current:true});throw Error("first promotion failed");}});
  return{code:process.exitCode,launched:existsSync(marker),written};
 }finally{spy.mockRestore();process.exitCode=exit??0;rmSync(root,{recursive:true,force:true});}
};
const refused="needs an implementation sealed from the current live tree",adopting="could not promote the current live tree";

test("an error of a promotion is gone once this run holds the sealed group",async()=>{
 const run=await install(true);
 expect(run.code).toBe(0);expect(run.launched).toBe(true);
 expect(run.written).not.toContain(refused);
 expect(run.written).not.toContain(adopting);
});

test("an error stays when nothing was sealed for this run",async()=>{
 const run=await install(false);
 expect(run.code).not.toBe(0);expect(run.launched).toBe(false);
});
''',
    SEALED + "/🧪️tests/current-capture.test.ts": '''import {expect,test} from "bun:test";
import {appendFileSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {readSealedReceiptV1,sealedEntryOfV1,sealedTreeDriftV1} from "../🟦️.ts";
import {missingFileV1,rememberStrictV1,resolveSealedImplementationV1,strictUnparsedV1} from "../📤️promotion/🟦️.ts";
import {fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1} from "./🧫️fixtures/🟦️.ts";

const promoting=async(save:(helper:string,round:number)=>void)=>{
 const root=makeFixtureWorkspaceV1("A"),helper=join(root,"tool/helper.ts"),original=readFileSync(helper,"utf8"),capture=fixtureCaptureV1(root);let round=0;
 try{
  return await resolveSealedImplementationV1(root,sealedEntryOfV1(root,fixtureEntryV1),{current:true,loader:fixtureLoaderV1,policy:testPolicyV1,capture:async signal=>{writeFileSync(helper,original);const candidate=await capture(signal);save(helper,round++);return candidate;}});
 }finally{rmSync(root,{recursive:true,force:true});}
};

test("a file saved during the walk is read again and does not end the run",async()=>{
 expect((await promoting((helper,round)=>{if(round===0)appendFileSync(helper,"\\n// saved\\n");})).status).toBe("promoted");
});

test("a file missing once during the walk is captured again",async()=>{
 expect((await promoting((helper,round)=>{if(round===0)rmSync(helper);})).status).toBe("promoted");
});

test("a file that stays missing is named",async()=>{
 await expect(promoting(helper=>rmSync(helper))).rejects.toThrow("tool/helper.ts");
});

test("imports that change after every walk are refused and name the file",async()=>{
 await expect(promoting((helper,round)=>writeFileSync(helper,'import d from"./data.json"with{type:"json"};export const v=d?'+round+':0;'))).rejects.toThrow("tool/helper.ts");
});

test("a shared generation seals a current run only from bytes that all match the tree after the reads",async()=>{
 const root=makeFixtureWorkspaceV1("A"),helper=join(root,"tool/helper.ts"),store=sealedEntryOfV1(root,fixtureEntryV1),capture=fixtureCaptureV1(root);
 try{
  const sealed=await resolveSealedImplementationV1(root,store,{current:true,generation:true,generationStartedMs:Date.now()-60_000,loader:fixtureLoaderV1,policy:testPolicyV1,capture:async signal=>{const candidate=await capture(signal);appendFileSync(helper,"\\n// saved after the read\\n");return candidate;}});
  expect(sealed.status).toBe("promoted");
  expect(sealedTreeDriftV1(root,readSealedReceiptV1(store,sealed.pointer.digest)!.tree!,testPolicyV1).fresh).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the missing file is found by name and parsed bytes are parsed once",()=>{
 const files=[{path:"never/there.ts",sha256:"a"},{path:"never/other.ts",sha256:"b"}];
 expect(missingFileV1(process.cwd(),files)).toBe("never/there.ts");
 rememberStrictV1(files,[{path:"never/other.ts"}]);
 expect(strictUnparsedV1(files).map(file=>file.path)).toEqual(["never/other.ts"]);
});
''',
})
