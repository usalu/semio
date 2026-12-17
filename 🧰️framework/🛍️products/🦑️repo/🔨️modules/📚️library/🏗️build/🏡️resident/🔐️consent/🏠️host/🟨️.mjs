/** 🏠️ The stable host of the macOS fleet jobs: a tiny signed app that launchd starts and that starts the real job as its child. macOS grants Files & Folders and Full Disk Access to the responsible process, which is the host, so the one grant the operator gives per machine is inherited by the replica, the relay, the compaction and every program they start, and survives every rebuild: the host is signed with the stable identity of the machine and its path, label and identifier never change. Off macOS nothing is built and the jobs run as before.
 * @see ../🔏️identity/🧬️schema/🔣️.json the policy (shared with the identity)
 * @see ./host.c the host program
 * @see https://developer.apple.com/documentation/servicemanagement/updating-helper-executables-from-earlier-versions-of-macos background items */
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {STABLE_IDENTITY_POLICY_V1 as policy,requirementV1,signStableIdentityV1,signatureClassV1} from "../🔏️identity/🟨️.mjs";
import {ensureMachineIdentityV1,readMachineIdentityV1,runToolV1} from "../🔏️identity/🗝️machine/🟨️.mjs";

const here=dirname(fileURLToPath(import.meta.url)),host=policy.host,SOURCE=join(here,host.source);

/** 📍️ The folders and files of the host below an account home (`HOME`-relative, no placeholder logic): the bundle, its executable and the folder that holds it. */
export const hostPathsV1=(home=homedir())=>{const directory=join(home,...host.directory),app=join(directory,host.app);return{directory,app,executable:join(app,"Contents","MacOS",host.executable),digest:join(app,"Contents","Resources","digest")};};

/** 🧾️ The program array of a macOS job under the host: the host executable first, the job after it (pure; `home` may be the placeholder of a service definition). */
export const hostProgramV1=(program,home=homedir())=>[`${home.replace(/\/+$/u,"")}/${[...host.directory,host.app,"Contents","MacOS",host.executable].join("/")}`,...program];

/** 🙋️ Whether a path is the host executable (the binary that macOS names as responsible for a job under the host). */
export const isHostExecutableV1=path=>typeof path==="string"&&path.endsWith(`/${host.app}/Contents/MacOS/${host.executable}`);

const infoPlist=()=>['<?xml version="1.0" encoding="UTF-8"?>','<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">','<plist version="1.0">',"<dict>",
 `<key>CFBundleIdentifier</key><string>${policy.identifiers.host}</string>`,`<key>CFBundleExecutable</key><string>${host.executable}</string>`,`<key>CFBundleName</key><string>${host.name}</string>`,
 "<key>CFBundlePackageType</key><string>APPL</string>","<key>CFBundleShortVersionString</key><string>1</string>","<key>LSBackgroundOnly</key><true/>","<key>LSMinimumSystemVersion</key><string>11.0</string>","</dict>","</plist>",""].join("\n");

/** 🔐️ The digest of everything that makes the host: its source, its bundle description and the requirement it is signed with; the same digest means the installed host is the wanted one. */
export const hostDigestV1=requirement=>createHash("sha256").update(readFileSync(SOURCE)).update(infoPlist()).update(requirement).digest("hex").slice(0,16);

const digestOf=paths=>{try{return readFileSync(paths.digest,"utf8").trim();}catch{return undefined;}};

/** 🏗️ Builds, signs and installs the host of an account unless the installed one is already the wanted one: compiles `host.c` with the system C compiler into a staging bundle, signs it with the stable identity (kind `host`), proves the requirement, and swaps it in with two renames (a running job keeps its old image). `unchanged` when the digest and the signature match, `unsupported` off macOS or when the mode is `off`, `failed` with the reason (the jobs then keep running without the host). The result names the `app` the operator grants Full Disk Access to once. `run`, `environment`, `home`, `platform` replace the system in tests. */
export async function ensureHostV1({home=homedir(),platform=process.platform,environment=process.env,run=runToolV1}={}){
 if(!policy.platforms.includes(platform)||environment[policy.environment]==="off")return{state:"unsupported"};
 const paths=hostPathsV1(home),made=await ensureMachineIdentityV1({home,platform,environment,run}),identity=readMachineIdentityV1({home,platform});
 if(identity===undefined)return{state:"failed",reason:made.state==="failed"?made.reason:"the signing identity of this machine is not readable"};
 const requirement=requirementV1("host",identity.sha1),wanted=hostDigestV1(requirement);
 if(digestOf(paths)===wanted&&existsSync(paths.executable)&&signatureClassV1(paths.app,{platform,run})==="stable")return{state:"unchanged",app:paths.app,executable:paths.executable,requirement};
 const staging=join(paths.directory,`.build-${process.pid}`),bundle=join(staging,host.app),executable=join(bundle,"Contents","MacOS",host.executable);
 try{
  rmSync(staging,{recursive:true,force:true});
  mkdirSync(join(bundle,"Contents","MacOS"),{recursive:true});mkdirSync(join(bundle,"Contents","Resources"),{recursive:true});
  writeFileSync(join(bundle,"Contents","Info.plist"),infoPlist());
  const compiler=host.compilers.find(name=>run("xcrun",["--find",name]).status===0);
  if(compiler===undefined)return{state:"failed",reason:`no C compiler (${host.compilers.join(", ")}): install the command line tools`};
  const compiled=run("xcrun",[compiler,"-O2","-Wall","-o",executable,SOURCE]);
  if(compiled.status!==0)return{state:"failed",reason:`compiler: ${compiled.output.trim().slice(-400)}`};
  writeFileSync(join(bundle,"Contents","Resources","digest"),`${wanted}\n`);
  const signed=await signStableIdentityV1(bundle,{kind:"host",platform,environment,run,home});
  if(signed.state!=="signed")return{state:"failed",reason:signed.reason??`signing: ${signed.state}`};
  const previous=`${paths.app}.previous`;
  rmSync(previous,{recursive:true,force:true});
  if(existsSync(paths.app))renameSync(paths.app,previous);
  renameSync(bundle,paths.app);
  rmSync(previous,{recursive:true,force:true});
  return{state:"built",app:paths.app,executable:paths.executable,requirement};
 }catch(error){return{state:"failed",reason:String(error?.message??error).slice(0,400)};}
 finally{rmSync(staging,{recursive:true,force:true});}
}
