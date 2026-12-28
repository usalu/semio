import {resolve} from "node:path";
import {discoverProcessTestFilesV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/🟦️.ts";
import {readTestFilePolicyV1,readTestFileTablesV1} from "../../../🔬️test-file/🟦️.ts";
import {landTypecheckCurrentV1} from "../🔬️typecheck/🟦️.ts";
import {LAND_BASELINE_POLICY_V1,landBaselineCurrentV1,landBaselineLedgerNameV1,landBaselineLookupV1,landBaselineTextV1,landBaselineUnsteadyListV1,type LandBaselineLanguageV1,type LandBaselinePortV1} from "../🟦️.ts";

/** 🎛️ What `repo land baseline` touches besides the checkout: the files it checks, the port that measures them and the size of one measured chunk; tests replace them. */
export type LandBaselineCommandPortsV1=Readonly<{files?:(root:string)=>readonly string[];chunk?:number}>;

/** 📂️ Every test file the suites tables of the test-file policy name, checkout-relative and sorted: what each owner root discovers, without the helpers its table declares. */
export function landBaselineFilesV1(root:string,discover:(directory:string)=>readonly string[]=discoverProcessTestFilesV1):readonly string[]{
 const rules=readTestFilePolicyV1(),tables=readTestFileTablesV1(root,rules),found=new Set<string>();
 for(const row of rules.tables){const helpers=new Set(tables.get(row.id)?.helpers??[]);for(const member of discover(resolve(root,row.root)))if(!helpers.has(member))found.add(row.root+"/"+member);}
 return Object.freeze([...found].sort());
}

const stamp=(at:number):string=>new Date(at).toISOString().slice(0,16).replace("T"," ");

/** ▶️ `repo land baseline [--list] [--json] [--dry-run]` (`--list` also names the unsteady test files). Without `--list` it checks every test file of the suites tables on the live tree without a stage, in chunks through `port` (idle fleet workers with no delta, else here), reporting progress after each chunk; a file whose live verdict is current is skipped and every chunk is stored when done, so a cancelled or interrupted run resumes where it stopped; `--dry-run` only counts what would run. With `--list` it prints the live reds the ledger records (`--json`: the ledger document). Returns the document it printed. */
export async function runLandBaselineV1(root:string,input:Readonly<{list:boolean;json:boolean;dryRun:boolean;language:LandBaselineLanguageV1;port:LandBaselinePortV1;write:(text:string)=>void;notice:(line:string)=>void;signal?:AbortSignal;cancelled:()=>Error}>,ports:LandBaselineCommandPortsV1={}):Promise<void>{
 const text=(key:string,values:Readonly<Record<string,string|number>>={})=>landBaselineTextV1(input.language,key,values),ledger=landBaselineLedgerNameV1();
 if(input.list){
  const current=landBaselineCurrentV1(root),typecheck=landTypecheckCurrentV1(root);
  const tests=current.reds.length?[text("list.header",{count:current.reds.length,ledger}),...current.reds.map(red=>"  "+(red.names.length?text("list.row",{file:red.file,count:red.names.length,names:red.names.join("; "),since:stamp(red.since)}):text("list.row.crashed",{file:red.file,since:stamp(red.since)})))]:[];
  const types=typecheck.length?[text("list.typecheck.header",{count:typecheck.length,ledger}),...typecheck.map(red=>"  "+text("list.typecheck.row",{file:red.file,count:red.diagnostics.length,codes:[...new Set(red.diagnostics.map(row=>row.code))].join(", "),since:stamp(red.since)}))]:[];
  const unsteady=landBaselineUnsteadyListV1(root,Date.now()),shaky=unsteady.length?[text("list.unsteady.header",{count:unsteady.length,ledger}),...unsteady.map(row=>"  "+text("list.unsteady.row",{file:row.file,times:row.times.length,last:stamp(row.times.at(-1)!),load:Math.round(row.load*10)/10,cpus:row.cpus,stage:row.stage,names:row.names.join("; ")||"-"}))]:[];
  input.write(input.json?JSON.stringify({...current,typecheck,unsteady},null,2):tests.length+types.length+shaky.length?[...tests,...types,...shaky].join("\n"):text("list.none",{ledger}));
  return;
 }
 const files=(ports.files??landBaselineFilesV1)(root),known=landBaselineLookupV1(root,files).hits.size;
 input.notice(text("fill.files",{total:files.length}));
 if(input.dryRun){input.write(input.json?JSON.stringify({version:1,total:files.length,cached:known,missing:files.length-known},null,2):text("fill.plan",{total:files.length,cached:known,missing:files.length-known}));return;}
 const size=ports.chunk??LAND_BASELINE_POLICY_V1.fillChunk;let done=0,passed=0,red=0,unknown=0,cached=0;
 for(let index=0;index<files.length;index+=size){
  if(input.signal?.aborted)throw input.cancelled();
  const rows=await input.port({files:files.slice(index,index+size),language:input.language,notice:input.notice,...input.signal?{signal:input.signal}:{}}).catch((error:unknown)=>{throw input.signal?.aborted?input.cancelled():error;});
  for(const row of rows){done++;if(row.cached)cached++;if(row.status==="passed")passed++;else if(row.status==="failed")red++;else unknown++;}
  input.notice(text("fill.progress",{done,total:files.length,red,unknown}));
 }
 const reds=landBaselineCurrentV1(root).reds;
 input.write(input.json?JSON.stringify({version:1,total:files.length,cached,passed,red,unknown,reds},null,2):text("fill.summary",{total:files.length,passed,red,unknown,cached,ledger,reds:reds.length}));
}
