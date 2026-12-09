import {createHash} from "node:crypto";
import {mkdir,readFile,rename,readdir,rm,stat,utimes,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {planRetentionV1} from "../🏛️service/🌐️host/🧹️retention/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🔏️ The declared numbers of a plan seal (single source: `./🧬️schema/🔣️.json`, definition `Policy`). */
export const PLAN_SEAL_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
/** 🔑️ The fields of a seal key in order, as declared. */
export const PLAN_SEAL_KEY_FIELDS_V1=Object.freeze([...schema.definitions.Key.const]);
const presentation=new Map(PLAN_SEAL_POLICY_V1.presentationOptions.map(option=>[option.name,option.value]));

/** 🧮️ The arguments a plan depends on: every presentation option (how a command prints, how many tasks run at once, which caches it asks) removed together with its value, everything after a lone `--` kept as is because it is forwarded to the task.
 * @see ./🧪️tests/🔣️.json */
export function canonicalPlanArgumentsV1(args){
 const kept=[];
 for(let at=0;at<args.length;at++){
  const argument=args[at];
  if(argument==="--"){kept.push(...args.slice(at));break;}
  const equals=argument.indexOf("="),name=equals<0?argument:argument.slice(0,equals),mode=presentation.get(name);
  if(mode===undefined){kept.push(argument);continue;}
  if(mode==="separate"&&equals<0)at++;
 }
 return kept;
}

/** 🔑️ The key of a sealed plan: the digest of the declared fields in the declared order; two requests share a seal exactly when everything the plan contains is equal. */
export function planSealKeyV1(fields){
 const values={version:PLAN_SEAL_POLICY_V1.version,...fields,targets:[...new Set(fields.targets)].sort(),arguments:canonicalPlanArgumentsV1(fields.arguments??[])};
 return createHash("sha256").update(JSON.stringify(PLAN_SEAL_KEY_FIELDS_V1.map(name=>values[name]??null))).digest("hex");
}

const hex=/^[0-9a-f]{64}$/u;
/** 🧾️ Whether a stored value is a sealed plan of this key: right version and key, the revision it pinned, the task rows, the optional slice document and well-formed footprint rows within the bound. */
export function sealedPlanEntryV1(entry,key){
 return typeof entry==="object"&&entry!==null&&entry.version===PLAN_SEAL_POLICY_V1.version&&entry.key===key&&hex.test(entry.revision??"")&&Array.isArray(entry.rows)&&entry.rows.every(row=>typeof row?.id==="string"&&Array.isArray(row.dependsOn))
  &&(entry.slice===undefined||typeof entry.slice==="object"&&entry.slice!==null)&&Array.isArray(entry.footprint)&&entry.footprint.length<=4194304&&entry.footprint.every(row=>Array.isArray(row)&&row.length===4&&row.every(part=>typeof part==="string"));
}

/** 🗄️ Opens the store of sealed plans in a folder: `read(key)` answers the entry or `undefined` (absent, unreadable, foreign); `write(key,entry)` writes atomically (temporary file, then rename) and prunes by age, bytes and count with the retention rules of the spilled plans of the host service; an entry above the declared size is refused with the reason instead of written.
 * @see ./🧪️tests/🟦️.ts */
export function createPlanSealStoreV1({directory,now=Date.now,policy=PLAN_SEAL_POLICY_V1}){
 const file=key=>join(directory,key+".json");
 const prune=async()=>{
  const at=now(),files=[];
  for(const name of await readdir(directory)){try{const status=await stat(join(directory,name));files.push({name,bytes:status.size,ageMilliseconds:Math.max(0,at-status.mtimeMs)});}catch{}}
  for(const name of planRetentionV1({files,policy:{retainMilliseconds:policy.retainMilliseconds,maximumAgeMilliseconds:policy.maximumAgeMilliseconds,maximumBytes:policy.maximumBytes,maximumEntries:policy.maximumEntries}}))await rm(join(directory,name),{force:true});
 };
 return Object.freeze({
  async read(key){
   let text;
   try{text=await readFile(file(key),"utf8");}catch(error){if(error?.code==="ENOENT")return undefined;throw error;}
   let entry;
   try{entry=JSON.parse(text);}catch{await rm(file(key),{force:true});return undefined;}
   if(!sealedPlanEntryV1(entry,key)){await rm(file(key),{force:true});return undefined;}
   const at=new Date(now());await utimes(file(key),at,at).catch(()=>undefined);
   return entry;
  },
  async write(key,entry){
   const body=JSON.stringify(entry),bytes=Buffer.byteLength(body);
   if(bytes>policy.maximumEntryBytes)return{written:false,reason:"size",bytes};
   await mkdir(directory,{recursive:true,mode:0o700});
   const temporary=file(key)+"."+process.pid+"."+Math.random().toString(36).slice(2,10)+".tmp";
   await writeFile(temporary,body,{mode:0o600});
   await rename(temporary,file(key));
   await prune().catch(()=>undefined);
   return{written:true,bytes};
  },
 });
}

/** 🗣️ The one line of the log for the outcome of a seal in both languages, `English / Deutsch`. */
export function planSealLineV1(key,fields={}){
 const fill=language=>schema.definitions.Texts.const[language][key].replace(/\{(\w+)\}/gu,(_all,name)=>String(fields[name]??""));
 return fill("en")+" / "+fill("de");
}
