import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🔀️ Who derives a list from the policy. */
export type WatchConsumerV1="nx"|"vite"|"replica";
/** 📦️ What the replica does with a class. */
export type WatchReplicateV1="never"|"protocol"|"allow-list"|"gitignore"|"inputs"|"always";
/** 🏷️ One path class of the policy. */
export type WatchClassV1=Readonly<{id:string;names?:readonly string[];rooted?:readonly string[];ticket?:"proof"|"script"|"input";replicate:WatchReplicateV1;unwatched:readonly WatchConsumerV1[];nested?:readonly WatchConsumerV1[];divergence:"counted"|"excluded"}>;
/** 🌀️ When the replica holds back a path that is rewritten again and again. */
export type WatchCoalesceV1=Readonly<{windowMilliseconds:number;freeChanges:number;windowByteBudget:number;minimumFreeChanges:number;byteWindowMilliseconds:number;byteWindowBudget:number;quietMilliseconds:number;firstHoldMilliseconds:number;maximumHoldMilliseconds:number;retainedPaths:number;exemptClasses:readonly string[]}>;
/** 🧾️ What makes a ticket file look like tool output that belongs in the generated folder. */
export type WatchToolOutputV1=Readonly<{extensions:readonly string[];minimumBytes:number;minimumRewrites:number;lookbackHours:number;listed:number}>;
/** 📜️ The declared policy value of the schema. */
export type WatchPolicyV1=Readonly<{version:1;ticketRoot:string;ticketScripts:string;ticketProofPrefix:string;nestedRepository:Readonly<{marker:string;walk:"never"}>;classes:readonly WatchClassV1[];toolOutput:WatchToolOutputV1;coalesce:WatchCoalesceV1;backlog:Readonly<{maximumBehindEvents:number;topSources:number;tailEvents:number}>;texts:Readonly<{backlog:Readonly<{en:string;de:string}>;toolOutput:Readonly<{en:string;de:string}>}>}>;
/** 🧭️ The ignore list one consumer derives. */
export type WatchListV1=Readonly<{names:readonly string[];roots:readonly string[]}>;

/** 📜️ The one watch-and-replication policy; changing a value there is the whole change and reverting it restores the former behaviour. */
export const WATCH_POLICY_V1:WatchPolicyV1=schema.definitions.Policy.const as unknown as WatchPolicyV1;

const plain=(text:string):string=>text.normalize("NFC").replaceAll("️","");

/** 🧮️ Compiles a policy into its classifier: the first class that matches a path decides, a path no class names is `source`. */
export function compileWatchPolicyV1(policy:WatchPolicyV1):(path:string)=>string{
 const root=plain(policy.ticketRoot).split("/"),scripts=plain(policy.ticketScripts);
 const classes=policy.classes.map(item=>({id:item.id,ticket:item.ticket,rooted:(item.rooted??[]).map(plain),names:new Set((item.names??[]).map(plain))}));
 const scope=(parts:readonly string[]):"proof"|"script"|"input"|undefined=>{
  if(parts.length<=root.length||root.some((part,index)=>parts[index]!==part))return undefined;
  const rest=parts.slice(root.length),at=rest.indexOf(scripts);
  if(at<0)return "input";
  return rest.length>at+3&&rest[at+2]!.startsWith(policy.ticketProofPrefix)?"proof":"script";
 };
 return path=>{
  const text=plain(path),parts=text.split("/"),ticket=scope(parts);
  for(const item of classes){
   if(item.ticket!==undefined){if(item.ticket===ticket)return item.id;continue;}
   if(item.rooted.some(prefix=>text===prefix||text.startsWith(prefix+"/"))||parts.some(part=>item.names.has(part)))return item.id;
  }
  return "source";
 };
}

const classify=compileWatchPolicyV1(WATCH_POLICY_V1);

/** 🏷️ The class id of a worktree-relative path under the declared policy. */
export const classifyPathV1=(path:string):string=>classify(path);

/** 🩺️ True when a path never makes a tree count as diverged. */
export function divergenceExcludedV1(path:string,policy:WatchPolicyV1=WATCH_POLICY_V1):boolean{
 const id=(policy===WATCH_POLICY_V1?classify:compileWatchPolicyV1(policy))(path);
 return policy.classes.find(item=>item.id===id)?.divergence==="excluded";
}

/** 🧭️ The names and rooted paths one consumer must never watch, derived from the classes that list it. */
export function consumerListV1(consumer:WatchConsumerV1,policy:WatchPolicyV1=WATCH_POLICY_V1):WatchListV1{
 const used=policy.classes.filter(item=>item.unwatched.includes(consumer));
 return Object.freeze({names:Object.freeze(used.flatMap(item=>item.names??[])),roots:Object.freeze(used.flatMap(item=>item.rooted??[]))});
}

/** 🪆️ The names one consumer drops below any folder, not only as top-level trees: the names of the classes that list it in `nested` (a recursive watcher cannot exclude a nested tree at its stream, so these events are dropped at delivery). */
export function nestedNamesV1(consumer:WatchConsumerV1,policy:WatchPolicyV1=WATCH_POLICY_V1):readonly string[]{
 return Object.freeze(policy.classes.filter(item=>item.nested?.includes(consumer)).flatMap(item=>item.names??[]));
}

/** 🛰️ The path segments no dev server may watch: every unwatched name and every single-component root. */
export function unwatchedSegmentsV1(consumer:WatchConsumerV1,policy:WatchPolicyV1=WATCH_POLICY_V1):readonly string[]{
 const list=consumerListV1(consumer,policy);
 return Object.freeze([...list.names,...list.roots.filter(root=>!root.includes("/"))]);
}

/** 📊️ One origin that is further behind than the bound and the classes that fill the journal tail. */
export type BacklogReportV1=Readonly<{over:readonly Readonly<{origin:string;events:number;bound:number}>[];top:readonly Readonly<{source:string;events:number;share:number}>[]}>;

/** 🌊️ Reports every origin whose event backlog exceeds the declared bound, worst first, with the busiest path classes of the given journal tail (the paths of recent events). */
export function backlogReportV1(behind:readonly Readonly<{origin:string;events:number}>[],tail:readonly string[],policy:WatchPolicyV1=WATCH_POLICY_V1):BacklogReportV1{
 const pick=policy===WATCH_POLICY_V1?classify:compileWatchPolicyV1(policy),counts=new Map<string,number>();
 for(const path of tail){const source=pick(path);counts.set(source,(counts.get(source)??0)+1);}
 const bound=policy.backlog.maximumBehindEvents;
 return Object.freeze({
  over:behind.filter(row=>row.events>bound).sort((left,right)=>right.events-left.events||left.origin.localeCompare(right.origin)).map(row=>Object.freeze({origin:row.origin,events:row.events,bound})),
  top:[...counts].sort((left,right)=>right[1]-left[1]||left[0].localeCompare(right[0])).slice(0,policy.backlog.topSources).map(([source,events])=>Object.freeze({source,events,share:Math.round(100*events/tail.length)}))
 });
}

/** 🗣️ The bilingual lines of a backlog report, one per origin over the bound; `both` joins English and German with a slash. */
export function backlogLinesV1(report:BacklogReportV1,language:"en"|"de"|"both",policy:WatchPolicyV1=WATCH_POLICY_V1):readonly string[]{
 const top=report.top[0],fill=(text:string,row:BacklogReportV1["over"][number]):string=>text.replaceAll("{origin}",row.origin).replaceAll("{events}",String(row.events)).replaceAll("{bound}",String(row.bound)).replaceAll("{source}",top?.source??"-").replaceAll("{share}",String(top?.share??0));
 return report.over.map(row=>language==="both"?`${fill(policy.texts.backlog.en,row)} / ${fill(policy.texts.backlog.de,row)}`:fill(policy.texts.backlog[language],row));
}

/** 📈️ What the journal says about one path over the look-back: how often it was published and how large its newest content is. */
export type PathActivityV1=Readonly<{path:string;bytes:number;rewrites:number}>;

/** 🧾️ The ticket files that look like tool output (compiler output, piped command output, logs) outside the generated folder: an input file of a ticket with a tool-output extension that is large or was rewritten often. Nothing is excluded or moved; the finding names the files so that their authors move them to `🗑️generated`, the folder CLAUDE.md names for generated output. Largest total traffic first, at most `toolOutput.listed`. */
export function toolOutputFindingsV1(activity:readonly PathActivityV1[],policy:WatchPolicyV1=WATCH_POLICY_V1):readonly PathActivityV1[]{
 const pick=policy===WATCH_POLICY_V1?classify:compileWatchPolicyV1(policy),{extensions,minimumBytes,minimumRewrites,listed}=policy.toolOutput,known=new Set(extensions);
 const looks=(row:PathActivityV1):boolean=>{
  const name=row.path.slice(row.path.lastIndexOf("/")+1),dot=name.lastIndexOf(".");
  return dot>0&&known.has(name.slice(dot+1).toLowerCase())&&pick(row.path)==="ticket-input"&&(row.bytes>=minimumBytes||row.rewrites>=minimumRewrites);
 };
 return Object.freeze(activity.filter(looks).sort((left,right)=>right.bytes*right.rewrites-left.bytes*left.rewrites||left.path.localeCompare(right.path)).slice(0,listed));
}

/** 🗣️ The bilingual line of every tool-output finding; `both` joins English and German with a slash. */
export function toolOutputLinesV1(findings:readonly PathActivityV1[],language:"en"|"de"|"both",policy:WatchPolicyV1=WATCH_POLICY_V1):readonly string[]{
 const folder=policy.classes.find(item=>item.id==="ticket-generated")?.names?.[0]??"",fill=(text:string,row:PathActivityV1):string=>text.replaceAll("{path}",row.path).replaceAll("{megabytes}",(row.bytes/1048576).toFixed(1)).replaceAll("{rewrites}",String(row.rewrites)).replaceAll("{hours}",String(policy.toolOutput.lookbackHours)).replaceAll("{folder}",folder);
 return findings.map(row=>language==="both"?`${fill(policy.texts.toolOutput.en,row)} / ${fill(policy.texts.toolOutput.de,row)}`:fill(policy.texts.toolOutput[language],row));
}

/** ⏳️ Decides per observed state of a path (its stamp and its size in bytes) whether a publish goes out now or waits. */
export type ChurnGateV1=Readonly<{admit(path:string,stamp:string,bytes?:number):"publish"|"hold"}>;

/** 🌀️ Coalesces rewrites of one path, whatever the path is (the exempt classes, the git state and the replica's own state, keep their order). The table keeps at most `retainedPaths` paths (a path evicted from it starts a new count; a held path is never evicted). The free changes of a window depend on the size: `max(minimumFreeChanges, min(freeChanges, floor(windowByteBudget / bytes)))`, so a small file keeps `freeChanges` and a file of `windowByteBudget` bytes or more ships once per window. A path that changes more often is held; a held path ships its newest state once it was quiet for `quietMilliseconds`, or when its hold ran out (`firstHoldMilliseconds`, doubled with every consecutive hold up to `maximumHoldMilliseconds`); a path that is still being rewritten when its hold ran out has no free changes left and is held again at once, so a file that is rewritten for hours ships once per `maximumHoldMilliseconds`, not every few seconds. Independently, a path that shipped `byteWindowBudget` bytes within `byteWindowMilliseconds` is held until that window ends and then ships its newest state, whatever the number of changes (a log of eleven megabytes rewritten in bursts shipped 837 MB in 24 hours). `stamp` names the observed state (modification time and size): asking again with the same stamp is a retry and counts no change and no bytes. The clock is injected. */
export function createChurnGateV1(now:()=>number,policy:WatchPolicyV1=WATCH_POLICY_V1):ChurnGateV1{
 const {windowMilliseconds,freeChanges,windowByteBudget,minimumFreeChanges,byteWindowMilliseconds,byteWindowBudget,quietMilliseconds,firstHoldMilliseconds,maximumHoldMilliseconds,retainedPaths,exemptClasses}=policy.coalesce,pick=policy===WATCH_POLICY_V1?classify:compileWatchPolicyV1(policy),exempt=new Set(exemptClasses);
 type Row={since:number;count:number;last:number;stamp:string;holds:number;shipSince:number;shipBytes:number;heldSince?:number;until?:number};
 const rows=new Map<string,Row>(),freeOf=(bytes:number):number=>Math.max(minimumFreeChanges,Math.min(freeChanges,Math.floor(windowByteBudget/Math.max(bytes,1))));
 const trim=():void=>{
  if(rows.size<retainedPaths)return;
  for(const [path,row] of rows){if(rows.size<retainedPaths)return;if(row.heldSince===undefined&&row.until===undefined)rows.delete(path);}
 };
 return Object.freeze({
  admit(path:string,stamp:string,bytes:number=0):"publish"|"hold"{
   if(exempt.has(pick(path)))return "publish";
   const time=now(),row=rows.get(path);
   if(row===undefined){trim();rows.set(path,{since:time,count:1,last:time,stamp,holds:0,shipSince:time,shipBytes:bytes});return "publish";}
   const idle=time-row.last,changed=row.stamp!==stamp,free=freeOf(bytes);
   if(changed){row.stamp=stamp;row.last=time;}
   const ship=():"publish"|"hold"=>{
    if(time-row.shipSince>=byteWindowMilliseconds){row.shipSince=time;row.shipBytes=0;}
    if(row.shipBytes>0&&row.shipBytes+bytes>byteWindowBudget){row.until=row.shipSince+byteWindowMilliseconds;return "hold";}
    row.shipBytes+=bytes;
    return "publish";
   };
   if(row.until!==undefined){
    if(time<row.until)return "hold";
    Object.assign(row,{since:time,count:1,until:undefined,heldSince:undefined,shipSince:time,shipBytes:0});
    return ship();
   }
   if(row.heldSince!==undefined){
    const duration=Math.min(firstHoldMilliseconds*2**(row.holds-1),maximumHoldMilliseconds),quiet=!changed&&idle>=quietMilliseconds;
    if(!quiet&&time-row.heldSince<duration)return "hold";
    if(quiet)row.holds=0;
    Object.assign(row,{since:time,count:quiet?1:free,heldSince:undefined});
    return ship();
   }
   if(time-row.since>=windowMilliseconds){const churning=row.holds>0&&idle<windowMilliseconds;row.since=time;row.count=churning?free:0;if(idle>=windowMilliseconds)row.holds=0;}
   if(!changed)return "publish";
   row.count+=1;
   if(row.count<=free)return ship();
   row.heldSince=time;row.holds+=1;
   return "hold";
  }
 });
}
