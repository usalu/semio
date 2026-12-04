/** 📸️ Runs the Viewer on an independently leased copy of a held acceptance cut. */
import {existsSync,lstatSync,mkdirSync,readFileSync,realpathSync,writeFileSync} from "node:fs";
import {basename,dirname,join,resolve} from "node:path";
import {snapshotBaseV1,snapshotRunV1,validateSnapshotReceiptV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import {snapshotLeaseOwnerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🟦️.ts";

const ticket=import.meta.dir,live=resolve(ticket,"../../../../../../.."),generated=join(ticket,"🗑️generated");
export const acceptedVerdict=(lines:readonly string[],digest:string)=>lines.filter(line=>/^The [0-9]+ files this command used are unchanged on the live tree: the result holds for it\.$/u.test(line)).length===1 && lines.filter(line=>line===`Result is bound to source snapshot ${digest.slice(0,19)} (root).`).length===1 && !lines.some(line=>/result (?:is void|does not hold)|verdict failed/i.test(line));

async function main(){
 const [tag,proof,...cargo]=process.argv.slice(2);
 if(!tag||!/^[a-z0-9][a-z0-9-]{0,40}$/u.test(tag)||!proof||resolve(dirname(proof))!==resolve(generated,basename(dirname(proof)))||!cargo.length)throw Error("Source tag, owned proof path and Cargo arguments required");
 const receiptFile=join(generated,`acceptance-source-${tag}.json`),document=JSON.parse(readFileSync(receiptFile,"utf8"));
 const {holderPid,...receipt}=document,source=receipt.snapshotRoot;
 if(validateSnapshotReceiptV1(receipt).length||receipt.consistent!==true||receipt.mode!=="root"||receipt.liveRoot!==live||typeof source!=="string"||realpathSync(source)!==source||basename(source)!==`process-acceptance-${tag}`||!Number.isSafeInteger(holderPid)||holderPid<1||lstatSync(source).isSymbolicLink())throw Error("Exact physical held source receipt required");
 const heldBase=dirname(source),lane=basename(source),owner=()=>snapshotLeaseOwnerV1(heldBase,lane,".lock");
 if(owner()!==holderPid)throw Error("Live source holder required");
 const base=await snapshotBaseV1(source);if(existsSync(base))throw Error("Independent source snapshot base already exists");
 mkdirSync(dirname(base),{recursive:true});
 const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_SOURCE_SNAPSHOT_FRESH:"1",SEMIO_MACHINE_STATE_DIRECTORY:join(live,".cache")};
 for(const name of ["SEMIO_SOURCE_SNAPSHOT","SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT","SEMIO_SOURCE_SNAPSHOT_RECEIPT","SEMIO_SOURCE_SNAPSHOT_USED"])delete environment[name];
 const lines:string[]=[],controller=new AbortController(),cancel=()=>controller.abort(Error("cancelled"));
 process.on("SIGINT",cancel);process.on("SIGTERM",cancel);
 try{
  const result=await snapshotRunV1({root:source,cwd:source,operation:["cargo"],mode:"root",entry:join(source,"📜️script.ts"),arguments:["repo","cargo",...cargo],environment,lane:"viewer",expectedDigest:receipt.digest,isolated:true},{base,signal:controller.signal,notice:line=>{lines.push(line);console.error(line);}});
  if(result.kind!=="spawned"||result.code!==0||result.receipt.digest!==receipt.digest||owner()!==holderPid||!acceptedVerdict(lines,receipt.digest))throw Error("Exact source run lacked a successful managed verdict");
  writeFileSync(proof,JSON.stringify({version:1,digest:receipt.digest,sourceRoot:source,holderPid,runRoot:result.receipt.snapshotRoot,verdict:"valid",exit:result.code})+"\n",{flag:"wx"});
 }finally{process.off("SIGINT",cancel);process.off("SIGTERM",cancel);}
}
if(import.meta.main)main().catch(error=>{console.error(error);process.exitCode=1;});
