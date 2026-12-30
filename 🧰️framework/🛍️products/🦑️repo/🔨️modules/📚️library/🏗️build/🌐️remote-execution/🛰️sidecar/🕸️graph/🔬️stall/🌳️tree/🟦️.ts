import farm from"./🏊️farm-worker/🔣️.json"with{type:"json"};
import type{WantedServerPolicyV1}from"../../../../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts";

/** 🌳️ One process of the table: `ps -axo pid=,ppid=,etime=,pcpu=,rss=,state=,command=`. */
export type ReadProcessRowV1=Readonly<{pid:number;parentPid:number;elapsedSeconds:number;cpu:number;rssMegabytes:number;state:string;command:string}>;

/** 🌳️ What the tree of a read does, summed (and, per process, the size the sum used): running, idle (no CPU for a minute) and paging (uninterruptible) processes, resident and physical memory, the largest process. */
export type ReadTreeSummaryV1=Readonly<{processes:number;running:number;idle:number;paging:number;rssMegabytes:number;footprintMegabytes:number|undefined;largest:Readonly<{pid:number;megabytes:number}>|undefined;members:readonly Readonly<{pid:number;parentPid:number;megabytes:number;worker?:true}>[]}>;

const ROW=/^\s*(\d+)\s+(\d+)\s+(?:(?:(\d+)-)?(?:(\d+):)?)(\d+):(\d+)\s+([\d.]+)\s+(\d+)\s+(\S+)\s+(.*)$/u;
const IDLE_SECONDS=60;
const FARM_WORKER=new RegExp(farm.pattern,"u");

/** 👷️ Whether a command line is one of a graph farm worker, the only processes of a read that may be ended on their own because the farm sends their jobs again; anything else, a command line that cannot be read included, is none.
 * @see ./🏊️farm-worker/🔣️.json */
export const isGraphFarmWorkerV1=(command:string):boolean=>FARM_WORKER.test(command);

/** 🌳️ The rows of the table text; lines that are not rows are ignored. */
export function parseProcessTableV1(text:string):readonly ReadProcessRowV1[]{
 const rows:ReadProcessRowV1[]=[];
 for(const line of text.split("\n")){
  const found=ROW.exec(line);if(found===null)continue;
  rows.push({pid:Number(found[1]),parentPid:Number(found[2]),elapsedSeconds:Number(found[3]??0)*86400+Number(found[4]??0)*3600+Number(found[5])*60+Number(found[6]),cpu:Number(found[7]),rssMegabytes:Math.round(Number(found[8])/1024),state:found[9]!,command:found[10]!});
 }
 return rows;
}

/** 🌳️ The root and every descendant of it. */
export function readTreeRowsV1(rows:readonly ReadProcessRowV1[],rootPid:number):readonly ReadProcessRowV1[]{
 const children=new Map<number,ReadProcessRowV1[]>();
 for(const row of rows){const list=children.get(row.parentPid);if(list)list.push(row);else children.set(row.parentPid,[row]);}
 const root=rows.find(row=>row.pid===rootPid);if(root===undefined)return[];
 const found=[root],seen=new Set([rootPid]);
 for(let at=0;at<found.length;at++)for(const child of children.get(found[at]!.pid)??[])if(!seen.has(child.pid)){seen.add(child.pid);found.push(child);}
 return found;
}

/** 🌳️ Sums the tree; `footprints` (megabytes per pid, where the system can say) beat the resident size, which leaves out what the system compressed or swapped. */
export function summarizeReadTreeV1(rows:readonly ReadProcessRowV1[],footprints:ReadonlyMap<number,number>|undefined):ReadTreeSummaryV1{
 let running=0,idle=0,paging=0,rss=0,footprint=0,measured=false,largest:{pid:number;megabytes:number}|undefined;const members:{pid:number;parentPid:number;megabytes:number;worker?:true}[]=[];
 for(const row of rows){
  rss+=row.rssMegabytes;
  if(row.state.startsWith("U"))paging++;
  else if(row.state.startsWith("R")||row.cpu>=5)running++;
  else if(row.cpu<0.5&&row.elapsedSeconds>=IDLE_SECONDS)idle++;
  const own=footprints?.get(row.pid);
  if(own!==undefined){measured=true;footprint+=own;}
  const size=own??row.rssMegabytes;members.push({pid:row.pid,parentPid:row.parentPid,megabytes:size,...isGraphFarmWorkerV1(row.command)?{worker:true as const}:{}});
  if(largest===undefined||size>largest.megabytes)largest={pid:row.pid,megabytes:size};
 }
 return{processes:rows.length,running,idle,paging,rssMegabytes:rss,footprintMegabytes:measured?footprint:undefined,largest,members};
}

/** 🌳️ The physical footprints of the output of the system tool `footprint`, in megabytes per pid. */
export function parseFootprintsV1(text:string):ReadonlyMap<number,number>{
 const found=new Map<number,number>();
 for(const line of text.split("\n")){
  const hit=/\[(\d+)\].*Footprint:\s*([\d.]+)\s*([KMG]B)/u.exec(line);if(hit===null)continue;
  const scale={KB:1/1024,MB:1,GB:1024}[hit[3] as"KB"|"MB"|"GB"];
  found.set(Number(hit[1]),Math.round(Number(hit[2])*scale));
 }
 return found;
}

const capture=async(command:readonly string[],milliseconds:number):Promise<string>=>{
 try{
  const child=Bun.spawn([...command],{windowsHide:true,stdin:"ignore",stdout:"pipe",stderr:"ignore"}),timer=setTimeout(()=>{try{child.kill("SIGKILL");}catch{}},milliseconds);
  try{return await new Response(child.stdout).text();}finally{clearTimeout(timer);}
 }catch{return"";}
};

/** 🌳️ The process table of the machine (nothing where the system has no `ps`). */
export async function readProcessTableV1(platform:string=process.platform):Promise<readonly ReadProcessRowV1[]>{
 if(platform==="win32")return[];
 return parseProcessTableV1(await capture(["ps","-axwwo","pid=,ppid=,etime=,pcpu=,rss=,state=,command="],10_000));
}

/** 🌳️ The physical footprints of `pids` where the system says them (macOS `footprint`); an empty map elsewhere. */
export async function readFootprintsV1(pids:readonly number[],platform:string=process.platform):Promise<ReadonlyMap<number,number>>{
 if(platform!=="darwin"||pids.length===0)return new Map();
 return parseFootprintsV1(await capture(["footprint",...pids.flatMap(pid=>["-p",String(pid)])],20_000));
}

/** 🌳️ The summary of the tree of `rootPid` now. */
export async function measureReadTreeV1(rootPid:number):Promise<ReadTreeSummaryV1>{
 const rows=readTreeRowsV1(await readProcessTableV1(),rootPid);
 return summarizeReadTreeV1(rows,await readFootprintsV1(rows.map(row=>row.pid)));
}

/** 🧯️ One farm child of a read: its pid and the memory it holds now. */
export type ReadMemoryChildV1=Readonly<{pid:number;megabytes:number}>;

/** 🧯️ What the machine says about the memory of a read: the pressure and the memory available, the memory held by the read process and everything that is not a child of it (`parentMegabytes`), the grant of the read itself (`parentGrantMegabytes`), the sum of every grant of the gate for the tree (`grantedMegabytes`, the read's grant included) and the farm children. */
export type ReadMemorySampleV1=Readonly<{pressure:string;availableMegabytes:number;parentMegabytes:number;parentGrantMegabytes:number|undefined;grantedMegabytes:number;children:readonly ReadMemoryChildV1[];totalMegabytes?:number;swapUsedMegabytes?:number|null;swapOutMegabytesPerSecond?:number|null;foregroundWaiting?:number}>;

/** 🧯️ What to do about the memory of a read and why: nothing, shed the children `pids` (the farm sends their jobs again), or stop the read. `budgetMegabytes` is the plan's own budget (the parent as it is plus the children as the gate funded them), `footprintMegabytes` what the tree holds. */
export type ReadMemoryActionV1=Readonly<{action:"none"|"shed"|"stop";why:"calm"|"working"|"settling"|"within-grant"|"unfunded"|"over-budget"|"largest"|"parent-over-grant";pids:readonly number[];footprintMegabytes:number;budgetMegabytes:number}>;

/** 🧯️ Decides what to do about a read that holds much memory. The read is judged against its own plan and never against a fixed multiple of its grant: the parent is what it is (it grew while it read), the children are funded by the gate (what it granted beyond the grant of the read, or what the grant of the read leaves unused: the workers are lent from it). Nothing happens unless the machine is really short (pressure critical, or pressure above normal with less than `memoryShortMegabytes` available) and the read has been silent for `memoryOverrunMilliseconds`. Then the children go first, the largest first until the rest fits their funding (one largest child when they fit already), and every `memoryShedSettleMilliseconds` again while the machine stays short; only a read without children whose own memory is `memoryOverrunFactor` times its grant is stopped.
 */
export function readMemoryActionV1(input:Readonly<{sample:ReadMemorySampleV1;silentMilliseconds:number;shedAgeMilliseconds:number|undefined;policy:Pick<WantedServerPolicyV1,"memoryOverrunFactor"|"memoryOverrunMilliseconds"|"memoryShortMegabytes"|"memoryShedSettleMilliseconds">}>):ReadMemoryActionV1{
 const{sample,policy}=input,live=sample.children.reduce((sum,child)=>sum+child.megabytes,0),grant=sample.parentGrantMegabytes??0,funded=Math.max(0,sample.grantedMegabytes-grant,grant-sample.parentMegabytes);
 const answer=(action:ReadMemoryActionV1["action"],why:ReadMemoryActionV1["why"],pids:readonly number[]=[]):ReadMemoryActionV1=>({action,why,pids,footprintMegabytes:sample.parentMegabytes+live,budgetMegabytes:sample.parentMegabytes+funded});
 const short=sample.pressure==="critical"||sample.pressure!=="normal"&&sample.availableMegabytes<policy.memoryShortMegabytes;
 if(!short)return answer("none","calm");
 if(input.silentMilliseconds<policy.memoryOverrunMilliseconds)return answer("none","working");
 if(sample.children.length>0){
  if(input.shedAgeMilliseconds!==undefined&&input.shedAgeMilliseconds<policy.memoryShedSettleMilliseconds)return answer("none","settling");
  const order=[...sample.children].sort((left,right)=>right.megabytes-left.megabytes||left.pid-right.pid);
  if(live<policy.memoryOverrunFactor*funded)return answer("shed","largest",[order[0]!.pid]);
  const pids:number[]=[];let rest=live;
  for(const child of order){if(rest<=funded)break;pids.push(child.pid);rest-=child.megabytes;}
  return pids.length>0?answer("shed","over-budget",pids):answer("shed","largest",[order[0]!.pid]);
 }
 if(sample.parentGrantMegabytes===undefined||sample.parentGrantMegabytes<=0)return answer("none","unfunded");
 return sample.parentMegabytes>=policy.memoryOverrunFactor*sample.parentGrantMegabytes?answer("stop","parent-over-grant"):answer("none","within-grant");
}

/** 🧯️ The sample {@link readMemoryActionV1} judges, from the tree of a read and the host view: the farm children are the processes whose command names a graph farm worker, everything else of the tree counts with the parent (never "whatever runs below the largest process": while a command replaces itself the largest one is its small supervisor, and the replacement below it would be ended as a surplus child); the grant of the read is the one the gate booked for `rootPid`, the granted sum every grant of a process of the tree. Without a host view the pressure is normal and nothing is judged. */
export function readMemorySampleV1(tree:ReadTreeSummaryV1,rootPid:number,view:Readonly<{host:Readonly<{pressure:string;availableMegabytes:number;totalMegabytes?:number;swapUsedMegabytes?:number|null;swapOutMegabytesPerSecond?:number|null}>;grants:readonly Readonly<{pid:number;reservedMegabytes:number}>[];waiters?:readonly Readonly<{request:Readonly<{priority:string}>}>[]}>|undefined):ReadMemorySampleV1{
 const pids=new Set(tree.members.map(member=>member.pid)),children=tree.members.filter(member=>member.worker===true).map(member=>({pid:member.pid,megabytes:member.megabytes})),total=tree.members.reduce((sum,member)=>sum+member.megabytes,0);
 return{pressure:view?.host.pressure??"normal",availableMegabytes:view?.host.availableMegabytes??Number.MAX_SAFE_INTEGER,parentMegabytes:total-children.reduce((sum,child)=>sum+child.megabytes,0),parentGrantMegabytes:view?.grants.find(grant=>grant.pid===rootPid)?.reservedMegabytes,grantedMegabytes:view?.grants.filter(grant=>pids.has(grant.pid)).reduce((sum,grant)=>sum+grant.reservedMegabytes,0)??0,children,...view===undefined?{}:{totalMegabytes:view.host.totalMegabytes,swapUsedMegabytes:view.host.swapUsedMegabytes,swapOutMegabytesPerSecond:view.host.swapOutMegabytesPerSecond,foregroundWaiting:view.waiters?.filter(waiter=>waiter.request.priority=="top"||waiter.request.priority=="interactive").length}};
}
