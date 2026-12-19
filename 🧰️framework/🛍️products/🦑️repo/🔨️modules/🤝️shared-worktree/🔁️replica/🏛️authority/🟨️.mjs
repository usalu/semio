/** 🏛️ The authority side of a divergence that no event repairs: a stale put (held, refused or a stale reassert) was applied by some peers while the coordinator kept its own file, whose bytes did not change and so emitted nothing. This module holds the pure verdict on one request of the healer (`reassert-authority`: republish the own content as a put on the stale content), the closed drop directory the healer writes batch files into and the daemon takes a rate limited slice from. Plain `.mjs` so the healer sidecar runs it without a type step; the engines that write the put are `reassertAuthorityV1` (TypeScript) and `reassert_authority` (Rust). Oracle: `./🧪️tests/🐍️.py`.
 * @see ./🧬️schema/🔣️.json
 */
import{randomBytes}from"node:crypto";
import{mkdirSync,readFileSync,readdirSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🏛️ The authority republish policy: where the requests of the healer are dropped, how many the daemon answers per turn and how often.
 * @see ./🧬️schema/🔣️.json */
export const AUTHORITY_POLICY_V1=schema.definitions.Policy.const;

const sha=value=>typeof value==="string"&&/^[0-9a-f]{64}$/u.test(value);

/** 🚫️ Whether a path is never answered: no plain relative path or inside a closed prefix. */
export function authorityExcludedV1(path){
 if(typeof path!=="string"||path===""||path.startsWith("/")||path.includes("\0")||path.includes("\\")||path.split("/").some(part=>part===""||part==="."||part===".."))return true;
 return AUTHORITY_POLICY_V1.excludedPrefixes.some(prefix=>path.startsWith(prefix));
}

/** ⚖️ The verdict on one request as a pure function (twin of `verdict` in `./🦀️.rs` and of the oracle `./🧪️tests/🐍️.py`): `republish` when the file is exactly the content the authority keeps, the register holds it as head and the stale base differs; otherwise the first reason that forbids it.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json */
export function authorityVerdictV1(input){
 if(authorityExcludedV1(input.path))return "excluded";
 if(input.base===input.sha256)return "same-base";
 if(input.file===null)return "gone";
 if(input.file==="other")return "not-file";
 if(input.file!==input.sha256)return "moved";
 return input.head===input.sha256?"republish":"unregistered";
}

/** 📮️ The drop directory of the requests of a worktree. */
export const authorityDirectoryV1=worktree=>join(worktree,AUTHORITY_POLICY_V1.directory);

/** 🖋️ Writes the requests of one round as one batch file (a temporary name first, then renamed, so the daemon never reads half a file) and returns its name; nothing is written for an empty list. */
export function writeAuthorityBatchV1(worktree,requests){
 if(requests.length===0)return undefined;
 const directory=authorityDirectoryV1(worktree),name=`${Date.now()}-${randomBytes(4).toString("hex")}${AUTHORITY_POLICY_V1.suffix}`,temporary=join(directory,`.${name}`);
 mkdirSync(directory,{recursive:true});
 try{writeFileSync(temporary,`${requests.map(row=>JSON.stringify(row)).join("\n")}\n`);renameSync(temporary,join(directory,name));}
 catch(error){rmSync(temporary,{force:true});throw error;}
 return name;
}

/** 📊️ How many requests wait in the drop directory (the rows of all finished batch files, counted up to `maximumBatches` files). */
export function pendingAuthorityRequestsV1(worktree){
 let count=0;
 try{
  for(const name of readdirSync(authorityDirectoryV1(worktree)).filter(item=>item.endsWith(AUTHORITY_POLICY_V1.suffix)&&!item.startsWith(".")).slice(0,AUTHORITY_POLICY_V1.maximumBatches)){
   try{count+=readFileSync(join(authorityDirectoryV1(worktree),name),"utf8").split("\n").filter(line=>line!=="").length;}catch{}
  }
 }catch{}
 return count;
}

const lastTake=new Map();

/** 🪣️ Takes at most `limit` requests (default `perTurn`) from the oldest batch files, at most one turn per `intervalMilliseconds` of a worktree: a batch that is read completely is removed, a partly read one is rewritten with the rest; rows that are malformed or older than `maximumAgeMilliseconds` are dropped. */
export function takeAuthorityRequestsV1(worktree,nowMs,limit=AUTHORITY_POLICY_V1.perTurn){
 const directory=authorityDirectoryV1(worktree);
 let names;
 try{names=readdirSync(directory).sort();}catch{return [];}
 if(nowMs-(lastTake.get(worktree)??-Infinity)<AUTHORITY_POLICY_V1.intervalMilliseconds)return [];
 const out=[];
 for(const name of names){
  const file=join(directory,name);
  if(name.startsWith(".")){try{if(nowMs-statSync(file).mtimeMs>AUTHORITY_POLICY_V1.maximumAgeMilliseconds)rmSync(file,{force:true});}catch{}continue;}
  if(!name.endsWith(AUTHORITY_POLICY_V1.suffix))continue;
  if(out.length>=limit)break;
  let text;
  try{if(statSync(file).size>AUTHORITY_POLICY_V1.maximumBatchBytes){rmSync(file,{force:true});continue;}text=readFileSync(file,"utf8");}catch{continue;}
  const rest=[];
  for(const line of text.split("\n")){
   if(line==="")continue;
   let row;
   try{row=JSON.parse(line);}catch{continue;}
   if(row?.version!==1||typeof row.path!=="string"||!sha(row.sha256)||!sha(row.base)||typeof row.hlc!=="string"||typeof row.origin!=="string"||!Number.isSafeInteger(row.atMs)||nowMs-row.atMs>AUTHORITY_POLICY_V1.maximumAgeMilliseconds)continue;
   if(out.length<limit)out.push(row);else rest.push(line);
  }
  if(rest.length===0)rmSync(file,{force:true});
  else{const temporary=join(directory,`.${name}.${randomBytes(3).toString("hex")}`);writeFileSync(temporary,`${rest.join("\n")}\n`);renameSync(temporary,file);}
 }
 lastTake.set(worktree,nowMs);
 return out;
}
