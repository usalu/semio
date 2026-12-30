/** 🌐 Census held paths under the current authored boundary and explicit recovery exclusions. */
import {createHash} from "node:crypto";
import {constants} from "node:fs";
import {lstat,open,readFile,writeFile} from "node:fs/promises";
import {homedir} from "node:os";
import {join,resolve} from "node:path";

const {compileIgnoreV1,localOnlyPathV1,litterPathV1,refusePathV1,sharedV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts"));
const scratch=join(import.meta.dir,"🗑️generated","queue-custody-0937");
const pinnedQueue="72f677fcc0869dd4b8f3dd9cab6494194ecb947120039029fe788293bf672846";
const pinnedExclusions="a7735bd2a0ad02646eea529c08418d1d1b0a6f2cbb7250789be27c3b399856f3";
const hash=(raw:Uint8Array)=>createHash("sha256").update(raw).digest("hex");
const folded=(name:string)=>name.normalize("NFKC").toUpperCase();

/** 🧬 Read the policy file from a fixed physical entry and reject concurrent changes. */
async function readPolicy(path:string):Promise<Buffer>{
 const before=await lstat(path,{bigint:true});
 if(!before.isFile()||before.size>1024n*1024n)throw Error("ignore file bounds");
 const fd=await open(path,constants.O_RDONLY|constants.O_NOFOLLOW);
 try{
  const stable=(current:typeof before)=>current.dev===before.dev&&current.ino===before.ino&&current.size===before.size&&
   current.mtimeNs===before.mtimeNs&&current.ctimeNs===before.ctimeNs;
  if(!stable(await fd.stat({bigint:true})))throw Error("ignore file changed before read");
  const raw=await fd.readFile();
  if(BigInt(raw.length)!==before.size||!stable(await fd.stat({bigint:true}))||!stable(await lstat(path,{bigint:true})))throw Error("ignore file changed during read");
  return raw;
 }finally{await fd.close();}
}

/** 🪜 Enumerate canonical ancestors for collision checks. */
function parents(name:string):string[]{
 const result:string[]=[];
 for(let slash=name.indexOf("/");slash>=0;slash=name.indexOf("/",slash+1))result.push(name.slice(0,slash));
 return result;
}

const [queueRaw,excludedRaw,ignoreRaw]=await Promise.all([
 readFile(join(scratch,"rows.jsonl")),
 readFile(join(homedir(),".local/share/semio/replica-recovery/protected-receive-paths-2545.json")),
 readPolicy(resolve(".gitignore")),
]);
if(hash(queueRaw)!==pinnedQueue||hash(excludedRaw)!==pinnedExclusions)throw Error("input provenance");
const excluded=JSON.parse(excludedRaw.toString()) as string[];
const rows=queueRaw.toString().trimEnd().split("\n").map(line=>JSON.parse(line) as {path:string;operation:[string,...unknown[]]});
if(excluded.length!==2545||rows.length!==42324)throw Error("input inventory");
const exact=new Set(excluded.map(folded)),ancestors=new Set([...exact].flatMap(parents));
const rules=compileIgnoreV1(ignoreRaw.toString());
const results:Record<string,Record<string,number>>={};
for(const {path,operation:[kind]} of rows){
 const name=folded(path),parts=name.split("/");
 const disposition=parts.some(part=>part===".GIT")?"git-realm":
  parts.some(part=>part===".CACHE"||part===".CLAUDE")||localOnlyPathV1(path)||litterPathV1(path)?"local-only":
  refusePathV1(path)!==undefined?"path-refused":
  exact.has(name)||ancestors.has(name)||parents(name).some(parent=>exact.has(parent))?"protected":
  !sharedV1(path,false,rules)?"current-ignore":
  "requires-cut";
 const tally=results[disposition]??={};
 tally[kind]=(tally[kind]??0)+1;
}
const report={rows:rows.length,ignoreSha256:hash(ignoreRaw),exclusionsSha256:pinnedExclusions,results};
await writeFile(join(scratch,"held-boundary-census-1041.json"),JSON.stringify(report),{flag:"wx",mode:0o600});
console.log(JSON.stringify(report));
