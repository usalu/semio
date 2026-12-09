import {markWardenSubjectsV1,planWardenSignalsV1,wardenSubjectIdV1,type HostWardenGrantV1,type HostWardenHostV1,type HostWardenPolicyV1,type HostWardenRowV1,type HostWardenSubjectV1,type HostWardenTablesV1} from '../🟦️.ts';

/** 🚨️ Selects only a dominant excessive descendant of a live granted door under acute host memory danger. */
export function findRunawayWardenBranchV1(policy:HostWardenPolicyV1,host:Pick<HostWardenHostV1,'totalMegabytes'|'availableMegabytes'|'pressure'>&Partial<Pick<HostWardenHostV1,'swapOutMegabytesPerSecond'|'compressedMegabytes'|'swapUsedMegabytes'>>,rows:readonly HostWardenRowV1[],subjects:readonly HostWardenSubjectV1[],grants:readonly HostWardenGrantV1[],now:number,protect:readonly string[],tables:HostWardenTablesV1,exclude:ReadonlySet<number>=new Set()):Readonly<{door:Readonly<{pid:number;start:string}>;subject:HostWardenSubjectV1}>|undefined{
 const danger=Math.min(policy.dangerMaximumMegabytes,Math.max(policy.dangerMinimumMegabytes,Math.floor(host.totalMegabytes*policy.dangerBasisPoints/10000)));
 const active=host.swapOutMegabytesPerSecond!=null&&Number.isFinite(host.swapOutMegabytesPerSecond)&&host.swapOutMegabytesPerSecond>=policy.memoryChurnMegabytesPerSecond&&host.compressedMegabytes!=null&&host.swapUsedMegabytes!=null&&Number.isFinite(host.compressedMegabytes)&&Number.isFinite(host.swapUsedMegabytes)&&host.compressedMegabytes>=0&&host.swapUsedMegabytes>=0&&host.compressedMegabytes+host.swapUsedMegabytes>=Math.floor(host.totalMegabytes*policy.memoryBackingGuardBasisPoints/10000);
 if(host.pressure!=='critical'||host.availableMegabytes>=danger&&!active)return undefined;
 const byPid=new Map(rows.map(row=>[row.pid,row] as const)),children=new Map<number,HostWardenRowV1[]>();if(byPid.size!==rows.length)return undefined;for(const row of rows){const list=children.get(row.parent)??[];list.push(row);children.set(row.parent,list);}
 const remaining=new Map(rows.map(row=>[row.pid,(children.get(row.pid)??[]).length] as const)),weights=new Map(rows.map(row=>[row.pid,row.memoryKilobytes] as const)),complete=new Set<number>(),queue=rows.filter(row=>remaining.get(row.pid)===0).map(row=>row.pid);
 for(let index=0;index<queue.length;index++){const pid=queue[index]!,row=byPid.get(pid)!;complete.add(pid);if(!byPid.has(row.parent))continue;weights.set(row.parent,weights.get(row.parent)!+weights.get(pid)!);const left=remaining.get(row.parent)!-1;remaining.set(row.parent,left);if(left===0)queue.push(row.parent);}
 const size=(pid:number):number=>Math.floor((weights.get(pid)??0)/1024),protectedText=(row:HostWardenRowV1)=>protect.some(value=>value!==''&&row.command.includes(value)),candidates:Readonly<{door:Readonly<{pid:number;start:string}>;subject:HostWardenSubjectV1}>[]=[];
 const dominant=(parent:number,minimum:number):HostWardenRowV1|undefined=>{const total=size(parent);let best:HostWardenRowV1|undefined;for(const child of children.get(parent)??[]){const megabytes=size(child.pid);if(!complete.has(child.pid)||megabytes<minimum||megabytes*10000<total*policy.runawayDominanceBasisPoints)continue;if(!best||megabytes>size(best.pid)||megabytes===size(best.pid)&&child.pid<best.pid)best=child;}return best;};
 for(const door of subjects){
  const root=byPid.get(door.pid),grant=grants.find(value=>value.pid===door.pid&&value.startMs!==undefined&&value.startMs>0&&root!==undefined&&Math.abs(now-root.elapsedSeconds*1000-value.startMs)<=5000);
  if(!door.door||door.interactiveService===true||!root||!root.start||door.start!==root.start||!grant||grants.filter(value=>value.pid===root.pid).length!==1||grant.interactiveService||grant.reservedMegabytes<=0)continue;
  let at:HostWardenRowV1|undefined=root;const ancestry=new Set<number>();let blocked=false;while(at&&!ancestry.has(at.pid)){ancestry.add(at.pid);if(protectedText(at)){blocked=true;break;}at=byPid.get(at.parent);}if(blocked||at)continue;
  const minimum=Math.max(policy.runawayMinimumMegabytes,grant.reservedMegabytes*policy.runawayGrantMultiple,Math.ceil(host.totalMegabytes*policy.runawayPhysicalBasisPoints/10000));if(!complete.has(root.pid))continue;
  let branch=dominant(root.pid,minimum);if(!branch)continue;
  for(;;){const next=dominant(branch.pid,minimum);if(!next)break;branch=next;}
  const members:HostWardenRowV1[]=[],stack=[branch.pid];while(stack.length){const pid=stack.pop()!,row=byPid.get(pid)!;members.push(row);for(const child of children.get(pid)??[])stack.push(child.pid);}
  const ids=new Set(members.map(row=>row.pid));if(members.some(row=>!row.start||exclude.has(row.pid)||protectedText(row)||tables.never.some(pattern=>new RegExp(pattern,'u').test(row.command)))||grants.some(value=>ids.has(value.pid))||subjects.some(value=>value.door&&ids.has(value.pid)))continue;
  if(planWardenSignalsV1(rows,{pid:branch.pid,scope:'tree'},tables).length!==members.length)continue;
  const subject:HostWardenSubjectV1={id:wardenSubjectIdV1(branch.pid,branch.start),pid:branch.pid,parent:branch.parent,start:branch.start,kind:'runaway-branch',rank:0,elapsedSeconds:branch.elapsedSeconds,megabytes:size(branch.pid),suspended:branch.stopped,suspendedSeconds:0,canSuspend:false,canCancel:true,scope:'tree',signal:'SIGTERM',grantMegabytes:grant.reservedMegabytes,owner:door.owner??''};
  const marked=markWardenSubjectsV1(rows,[subject],tables)[0]!;if(marked.service&&!marked.underService)continue;
  candidates.push({door:{pid:root.pid,start:root.start},subject:marked});
 }
 return candidates.sort((a,b)=>b.subject.megabytes-a.subject.megabytes||a.subject.pid-b.subject.pid)[0];
}
