/** 🩺️ The read-only gate verb `service`: the launchd jobs (macOS) or systemd user units (Linux) of the fleet, presence, mode and code signature of the fleet host binaries, and the last TCC lines about the own binaries. Every part is read by a fixed program with fixed arguments and a timeout, named by `Policy.serviceReport` of the mesh schema; the caller chooses nothing. Node built-ins only and no import of the gate, so the gate installs it as a companion of its closure and hands in its policy and its spawn helper. The parsers are pure and shared with the Rust twin and the Python oracle through `🧪️tests/🧫️fixtures/🩺️service.json`.
 * @see ../🧬️schema/🔣️.json `Policy.serviceReport`, `GateService`
 * @see ../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🏠️host/🟨️.mjs `hostPathsV1`, the binaries
 * @see ../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs `classifyRequirementV1`, the signature classes
 * @see https://keith.github.io/xcode-man-pages/launchctl.1.html
 * @see https://www.freedesktop.org/software/systemd/man/latest/systemctl.html
 */
import {lstatSync} from "node:fs";
import {join} from "node:path";

const cut=(text,length)=>Array.from(text).slice(0,length).join("");
const integer=text=>typeof text==="string"&&/^-?\d{1,10}$/u.test(text)?Number(text):null;
const escape=text=>text.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&");
const NONE=Object.freeze({loaded:null,state:null,pid:null,lastExitCode:null,runs:null,program:null});

/** 📟️ The fixed fields of one `launchctl print <domain>/<uid>/<label>` answer, read only from the lines of the job block itself (nested blocks such as `arguments` or `endpoints` are skipped): `state`, `pid`, the code of `last exit code` (`null` for `(never exited)`), `runs` and `program`; `loaded` when the job block holds a field. A pure function. */
export function serviceLaunchdV1(text,policy){
 const fields=new Map();let depth=0;
 for(const line of String(text).split("\n")){
  const row=line.trim();
  if(row.endsWith("{")){depth++;continue;}
  if(row==="}"){depth=Math.max(0,depth-1);continue;}
  const match=depth===1?/^([a-z][a-z ]*?) = (.*)$/u.exec(row):null;
  if(match!==null&&!fields.has(match[1]))fields.set(match[1],match[2]);
 }
 const value=key=>fields.has(key)?cut(fields.get(key),policy.textCharacters):null,pid=integer(fields.get("pid")),runs=integer(fields.get("runs")),code=/^(-?\d{1,10})(?::|$)/u.exec(fields.get("last exit code")??"");
 return {loaded:fields.size>0,state:value("state"),pid:pid!==null&&pid>0?pid:null,lastExitCode:code===null?null:Number(code[1]),runs:runs!==null&&runs>=0?runs:null,program:value("program")};
}

/** 🎛️ The fixed fields of one `systemctl --user show <unit> --property=…` answer (`Key=Value` lines): `loaded` from `LoadState`, `state` as `ActiveState (SubState)`, `pid` from `MainPID` (0 is none), `lastExitCode` from `ExecMainStatus`, `program` the `path=` of `ExecStart`; systemd counts no runs. A pure function. */
export function serviceSystemdV1(text,policy){
 const fields=new Map();
 for(const line of String(text).split("\n")){const at=line.indexOf("=");if(at>0&&!fields.has(line.slice(0,at)))fields.set(line.slice(0,at),line.slice(at+1).trim());}
 const load=fields.get("LoadState"),active=fields.get("ActiveState"),sub=fields.get("SubState"),pid=integer(fields.get("MainPID")),program=/(?:^|[{ ;])path=([^ ;]+)/u.exec(fields.get("ExecStart")??"")?.[1];
 return {loaded:load===undefined?null:load==="loaded",state:active===undefined||active===""?null:cut(sub===undefined||sub===""?active:`${active} (${sub})`,policy.textCharacters),pid:pid!==null&&pid>0?pid:null,lastExitCode:integer(fields.get("ExecMainStatus")),runs:null,program:program===undefined?null:cut(program,policy.textCharacters)};
}

/** 🔏️ The code signature of one `codesign -d -vvv -r- <path>` answer (stdout and stderr together; `CDHash` is printed from verbosity 3 on): `Identifier`, `TeamIdentifier` (`not set` is none), whether `Signature=adhoc`, `CDHash` and the class of the designated requirement by the rules of `classifyRequirementV1` of the identity (`stable` for a fixed identifier of `identifiers` with a certificate leaf hash, `certificate`, `cdhash`, `unsigned`, `unknown`). A pure function. */
export function serviceSignatureV1(text,policy){
 const body=String(text);
 if(/code object is not signed|not signed at all/iu.test(body))return {identifier:null,team:null,adhoc:false,cdhash:null,class:"unsigned"};
 const field=key=>{const match=new RegExp(`^${key}=(.*)$`,"mu").exec(body);return match===null?null:match[1].trim();};
 const identifier=field("Identifier"),team=field("TeamIdentifier"),cdhash=field("CDHash"),line=body.split(/\r?\n/u).map(row=>row.replace(/^#\s*/u,"").trim()).find(row=>row.startsWith("designated => "));
 const stable=new RegExp(`^designated => identifier "(?:${policy.identifiers.map(escape).join("|")})" and certificate leaf = H"[0-9a-f]{40}"$`,"u");
 const kind=line===undefined?"unknown":stable.test(line)?"stable":/\b(anchor|certificate)\b/u.test(line)?"certificate":/^designated => (cdhash H"[0-9a-f]+"(?: or )?)+$/u.test(line)?"cdhash":"unknown";
 return {identifier:identifier===null||identifier===""?null:cut(identifier,policy.textCharacters),team:team===null||team===""||team==="not set"?null:cut(team,policy.textCharacters),adhoc:/^Signature=adhoc$/mu.test(body),cdhash:cdhash!==null&&/^[0-9a-f]{40,64}$/u.test(cdhash)?cdhash:null,class:kind};
}

/** 🚦️ The fixed predicate of the TCC lines: the subsystem of the policy and a message that names one of the own identifiers. A pure function of the policy. */
export const serviceTccPredicateV1=policy=>`subsystem == "${policy.tcc.subsystem}" AND (${policy.identifiers.map(identifier=>`eventMessage CONTAINS "${identifier}"`).join(" OR ")})`;

/** 📑️ The entries of one `log show --style compact` answer: every line that starts with a timestamp (`<date> <time>.<ms> <type> <process>[<pid>:<tid>] <message>`; the header and continuation lines are dropped), the last `tcc.maximumLines`, each message cut to `textCharacters`; `truncated` when more matched. A pure function. */
export function serviceTccLinesV1(text,policy){
 const rows=[];
 for(const line of String(text).split("\n")){
  const match=/^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}\.\d{3})\s+(\S{1,4})\s+([^[]{1,200})\[(\d{1,10}):[0-9a-fx]{1,20}\](?: (.*))?$/u.exec(line.replace(/\r$/u,""));
  if(match!==null)rows.push({at:match[1],type:match[2],process:cut(match[3].trim(),80),pid:Number(match[4]),text:cut(match[5]??"",policy.textCharacters)});
 }
 return {lines:rows.slice(-policy.tcc.maximumLines),truncated:rows.length>policy.tcc.maximumLines};
}

/** 🧯️ The typed failure of one spawn (`{status,stdout,stderr,error}` of `spawnSync`): `timeout`, `overflow` (more output than the buffer), `spawn` (the program did not start), `exit` (a status other than 0, with the first `errorCharacters` of its output), `null` for a clean exit. */
export function serviceErrorV1(out,policy){
 const code=out.error?.code,text=value=>cut(String(value??"").trim(),policy.errorCharacters);
 if(code==="ETIMEDOUT")return {reason:"timeout",exitCode:null,text:text(out.error.message)};
 if(code==="ENOBUFS")return {reason:"overflow",exitCode:null,text:text(out.error.message)};
 if(out.error!==undefined&&out.error!==null)return {reason:"spawn",exitCode:null,text:text(out.error.message??out.error)};
 return out.status===0?null:{reason:"exit",exitCode:Number.isInteger(out.status)?out.status:null,text:text(`${out.stderr??""}${out.stdout??""}`)};
}

const unitOf=(label,out,parse,policy,missing)=>{
 if(missing)return {label,...NONE,loaded:false,error:null};
 const error=serviceErrorV1(out,policy);
 return error===null?{label,...parse(out.stdout??"",policy),error:null}:{label,...NONE,error};
};

/** 🩺️ The record of the gate verb `service` (`GateService`): on macOS the launchd jobs of `launchd.labels` in the domain of `uid` (a job launchd does not know is `loaded: false`), the binaries of `codesign.binaries` below `home` (absent ones are only `present: false`; a present one gets its kind, its permission bits and its signature) and the TCC lines of the fixed predicate within `tcc.window`; on Linux the systemd user units of `systemd.units` through `environment` (none: every unit carries the error `no-user-manager`) and no binaries or TCC lines; on Windows no part. `run(program,args,timeoutMilliseconds,environment)` is the spawn helper of the gate; a failing program gives the typed `error` of its part and never throws. */
export function serviceReportV1({platform,policy,home,uid,nowMs,run,environment,stat=lstatSync}){
 const spawn=(program,args,timeout)=>run(program,args,timeout,environment);
 const units=platform==="macos"?policy.launchd.labels.map(label=>{const out=spawn(policy.launchd.program,["print",`${policy.launchd.domain}/${uid}/${label}`],policy.launchd.timeoutMilliseconds);return unitOf(label,out,serviceLaunchdV1,policy,out.error===undefined&&out.status===policy.launchd.missingStatus);})
  :platform==="linux"?policy.systemd.units.map(unit=>environment===undefined?{label:unit,...NONE,error:{reason:"no-user-manager",exitCode:null,text:""}}:unitOf(unit,spawn(policy.systemd.program,["--user","show",unit,`--property=${policy.systemd.properties.join(",")}`],policy.systemd.timeoutMilliseconds),serviceSystemdV1,policy,false)):null;
 const binaries=platform!=="macos"?null:policy.codesign.binaries.map(row=>{
  const path=join(home,...row.path);let info;
  try{info=stat(path);}catch{return {name:row.name,present:false,kind:null,mode:null,signature:null,error:null};}
  const out=spawn(policy.codesign.program,["-d","-vvv","-r-",path],policy.codesign.timeoutMilliseconds),signature=out.error===undefined||out.error===null?serviceSignatureV1(`${out.stdout??""}\n${out.stderr??""}`,policy):null,error=signature?.class==="unsigned"?null:serviceErrorV1(out,policy);
  return {name:row.name,present:true,kind:info.isSymbolicLink()?"link":info.isDirectory()?"directory":info.isFile()?"file":"other",mode:(info.mode&0o7777).toString(8).padStart(4,"0"),signature:error===null?signature:null,error};
 });
 const tcc=platform!=="macos"?null:(()=>{
  const predicate=serviceTccPredicateV1(policy),out=spawn(policy.tcc.program,["show","--last",policy.tcc.window,"--style","compact","--predicate",predicate],policy.tcc.timeoutMilliseconds),error=serviceErrorV1(out,policy);
  return {predicate,window:policy.tcc.window,...error===null?serviceTccLinesV1(out.stdout??"",policy):{lines:[],truncated:false},error};
 })();
 return {version:1,platform,wallMs:nowMs,units,binaries,tcc};
}
