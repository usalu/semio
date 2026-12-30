import {spawn,type ChildProcess} from "node:child_process";
import {createHash} from "node:crypto";
import {createReadStream,createWriteStream} from "node:fs";
import {mkdtemp,readFile,readdir,rm,stat,statfs,writeFile} from "node:fs/promises";
import {homedir} from "node:os";
import {delimiter,join,relative,resolve,sep} from "node:path";
import {checkoutSnapshotProvesV1,withVerifiedCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {verifySingleRustTest} from "./native-test-report.ts";
import {withGoldenOverlay,oracle,oracleSha256,type GoldenSource} from "./jack-golden-overlay-custody.ts";
const workspace=process.cwd(),ticket=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/JACK-PRODUCTION-READINESS-AND-PAGES-RELEASE"),gen=join(ticket,"🗑️generated"),digest="01ed95118a49a190e8eecfc84f475083359fcd9dcc48cb732558a9a8a87eb6a9",jack="✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack",lock=join(jack,"Cargo.lock"),golden="hoisted_snapshot_10::populated_public_owner::sqlite_snapshot_jack_populated_actual_app_public_both_forms";
const companion="hoisted_snapshot_10::populated_public_owner::sqlite_snapshot_jack_populated_public_independent_edit_retirement";
const mode = process.argv[2];
const useOverlay = mode === "--retry-overlay" || mode === "--check-overlay";
const retry = mode === "--retry" || useOverlay;
const record = useOverlay ? "jack-golden-overlay-native" : retry ? "jack-golden-retry" : "jack-golden-native";
if (mode && !retry) throw Error("Unknown Jack golden source mode");
const pins=JSON.parse(await readFile(join(gen,"jack-golden-candidate-pins.json"),"utf8")),metadata=JSON.parse(await readFile(join(gen,"jack-golden-physical-metadata.json"),"utf8")),source=[...pins.source.files,...pins.extra].map((x:{path:string;sha256:string})=>[x.path,x.path===lock?pins.lockCandidate:x.sha256] as const);
source.push([oracle,oracleSha256]);
if(metadata.digest!==digest||metadata.lock!==pins.lockCandidate)throw Error("metadata provenance mismatch");
if (retry) {
 const registry = await Bun.file(join(gen, "jack-golden-registry-ready.json")).json();
 if (registry.source !== digest || registry.lock !== pins.lockCandidate || registry.cargoHome !== join(homedir(), ".cargo")) {
  throw Error("The retried golden needs its exact seeded native registry");
 }
}
if (mode === "--check-overlay") {
 const inspected = await withGoldenOverlay(source, pins.lockCandidate, async held => held);
 console.log("Jack golden overlay source proved", JSON.stringify(inspected));
 process.exit(0);
}
const available=async()=>{const s=await statfs(workspace);return s.bavail*s.bsize};
if(await available()<8*1024**3)throw Error("native entry requires 8 GiB available");
const cancellation = new AbortController();
const stop = () => cancellation.abort();
process.once("SIGINT", stop);
process.once("SIGTERM", stop);

/** 🧯️ Waits for the owned process and its streams to close before retiring its log. */
function takeTerminal(child: ChildProcess) {
 return new Promise<{ code: number | null; signal: string | null }>((ok, fail) => {
  let failure: Error | undefined;
  child.once("error", error => { failure = error; });
  child.once("close", (code, signal) => failure ? fail(failure) : ok({ code, signal }));
 });
}

async function build(held: GoldenSource) {
 if(await available()<8*1024**3)throw Error("native compile requires 8 GiB available");
 const parsed=Bun.TOML.parse(await readFile(join(held.root,"rust-toolchain.toml"),"utf8")) as any,toolroot=join(homedir(),".rustup/toolchains"),installed=(await readdir(toolroot)).filter(x=>x.startsWith(parsed.toolchain.channel+"-"));if(installed.length!==1)throw Error("pinned toolchain not unique");
 const bin=join(toolroot,installed[0],"bin"),cargo=join(bin,process.platform==="win32"?"cargo.exe":"cargo"),rustc=join(bin,process.platform==="win32"?"rustc.exe":"rustc"),output=await mkdtemp(join(homedir(),".l/3f08/jn-")),args=["test","--offline","--locked","--manifest-path",join(held.root,jack,"Cargo.toml"),"-p","semio-s-artifact-trinity-jack","--lib","--no-run","--message-format=json-render-diagnostics","-j","1"],env={...process.env,PATH:bin+delimiter+process.env.PATH,RUSTC:rustc,RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",CARGO_HOME:join(homedir(),".cargo"),CARGO_TARGET_DIR:join(output,"t"),CARGO_BUILD_BUILD_DIR:join(output,"b")};
 delete env.RUST_MIN_STACK;
 console.log("source verified; Cargo entering",JSON.stringify({sourceDigest:held.sourceDigest,output,cargo,args}));
 const log=createWriteStream(join(gen,`${record}-cargo.jsonl`),{flags:"wx"}),child=spawn(cargo,args,{cwd:held.root,env,signal:cancellation.signal,stdio:["ignore","pipe","pipe"]});let pending="",artifacts:any[]=[],low=false;
 child.stdout.on("data",chunk=>{const s=chunk.toString();log.write(s);pending+=s;let i;while((i=pending.indexOf("\n"))>=0){const line=pending.slice(0,i);pending=pending.slice(i+1);try{const x=JSON.parse(line);if(x.reason==="compiler-artifact"&&x.package_id===held.packageId&&x.target?.name==="semio_s_artifact_trinity_jack"&&x.profile?.test===true&&typeof x.executable==="string")artifacts.push(x.executable)}catch{}}});
 child.stderr.on("data",chunk=>{log.write(chunk);process.stderr.write(chunk)});
 const timer=setInterval(()=>{available().then(free=>{if(free<2*1024**3){low=true;child.kill("SIGTERM")}}).catch(()=>{low=true;child.kill("SIGTERM")})},5000);
 const compile=await takeTerminal(child).finally(async()=>{
  clearInterval(timer);
  await new Promise<void>(ok=>log.end(ok));
 });
 const unique=[...new Set(artifacts)];const data:any={digest:held.sourceDigest,lock:pins.lockCandidate,root:held.root,output,cargo,args,compile,lowDisk:low,artifacts:unique,freeAfter:await available(),metadataSha256:held.metadataSha256};
 const clean = async () => { await rm(output,{recursive:true,force:true}); data.outputRemoved=true; };
 if(compile.code!==0||unique.length!==1){if(compile.signal===null&&!cancellation.signal.aborted)await clean();return data;}
 const executable=unique[0],distance=relative(output,executable);if(!distance||distance===".."||distance.startsWith(".."+sep))throw Error("test executable outside owned output");
 const hash=createHash("sha256");for await(const chunk of createReadStream(executable))hash.update(chunk);const size=(await stat(executable)).size;data.executable={path:executable,sha256:hash.digest("hex"),bytes:size};
 async function runExact(filter:string, suffix:string) {
 console.log("running exact default-stack golden",filter);
 const testLogPath = join(gen, `${record}-${suffix}.log`);
 const testLog = createWriteStream(testLogPath, { flags: "wx" });
 const test = spawn(executable, [filter, "--exact"], { cwd: held.root, env, signal: cancellation.signal, stdio: ["ignore", "pipe", "pipe"] });
 test.stdout.pipe(testLog, { end: false });
 test.stderr.pipe(testLog, { end: false });
 const terminal = await takeTerminal(test).finally(() => new Promise<void>(ok => testLog.end(ok)));
 const transcript = await readFile(testLogPath);
 let reportVerified = false;
 if (terminal.code === 0 && terminal.signal === null) {
  try {
   verifySingleRustTest(transcript.toString("utf8"), filter);
   reportVerified = true;
  } catch (error) {
   console.error(error);
  }
 }
 return { ...terminal, filter, rustMinStack: "unset", reportVerified, transcriptSha256: createHash("sha256").update(transcript).digest("hex") };
 }
 data.test = await runExact(golden, "test");
 data.companion = await runExact(companion, "companion-test");
 if(data.test.signal===null&&data.companion.signal===null&&!cancellation.signal.aborted)await clean();
 return data;
}

const sourceScope = useOverlay
 ? withGoldenOverlay(source, pins.lockCandidate, build)
 : withVerifiedCheckoutSnapshotV1({workspace,digest,signal:cancellation.signal,immutableFiles:true},async held=>{
  const proof=await checkoutSnapshotProvesV1(held.root,source);
  if(proof.proved!==source.length||proof.missing.length||proof.differing.length)throw Error("candidate inputs drifted");
  return build({root:held.root,sourceDigest:digest,packageId:metadata.packageId,metadataSha256:metadata.metadataSha256});
 });
const result=await sourceScope.finally(() => {
 process.removeListener("SIGINT", stop);
 process.removeListener("SIGTERM", stop);
});
await writeFile(join(gen,`${record}-receipt.json`),JSON.stringify(result,null,2)+"\n",{flag:"wx"});console.log("source postcheck passed; receipt",JSON.stringify(result));if(result.compile.code!==0||!result.test?.reportVerified||!result.companion?.reportVerified)process.exitCode=1;
