from pathlib import Path
import re
import difflib
root=Path.cwd()
source=root/"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"
ticket=Path(__file__).parent
s=source.read_text()
original=s
s=s.replace('footprint?:(pid:number)=>Promise<number|null>', 'footprint?:(pid:number,scope?:Readonly<{excluded:ReadonlySet<number>}>)=>Promise<number|null>')
s=s.replace('footprint:pid=>observeTreeMegabytesV1(pid)', 'footprint:(pid,scope)=>observeTreeMegabytesV1(pid,undefined,undefined,undefined,undefined,undefined,undefined,scope?{attached:[],excluded:scope.excluded}:undefined)')
a=s.index(' const footprints=new Map');b=s.index(' const ancestorsOf=',a)
s=s[:a]+''' const footprints=new Map<string,Readonly<{atMs:number;megabytes:number;scope:string}>>();
 let probeCursor=0;
 const measure=async(rows:readonly HostWardenRowV1[],subjects:readonly HostWardenSubjectV1[],now:number):Promise<readonly HostWardenSubjectV1[]>=>{
  const probe=ports.footprint;
  const owners=(table:readonly HostWardenRowV1[])=>{
   const byPid=new Map(table.map(row=>[row.pid,row] as const)),ids=new Set(subjects.map(subject=>subject.pid)),owned=new Map<number,HostWardenRowV1[]>();
   for(const row of table){const seen=new Set<number>();let at:HostWardenRowV1|undefined=row;while(at&&!seen.has(at.pid)){seen.add(at.pid);if(ids.has(at.pid)){const list=owned.get(at.pid)??[];list.push(row);owned.set(at.pid,list);break;}at=byPid.get(at.parent);}}
   return {byPid,owned};
  };
  const current=owners(rows),signature=(owned:readonly HostWardenRowV1[])=>owned.map(row=>`${row.pid}:${row.start}:${row.parent}`).sort().join("|");
  const within=(pid:number,root:number,table:ReadonlyMap<number,HostWardenRowV1>):boolean=>{
   const seen=new Set<number>();let row=table.get(pid);
   while(row&&!seen.has(row.pid)){seen.add(row.pid);if(row.parent===root)return true;row=table.get(row.parent);}
   return false;
  };
  const nested=(subject:HostWardenSubjectV1)=>{
   const found=subjects.filter(other=>other.pid!==subject.pid&&within(other.pid,subject.pid,current.byPid));
   return found.filter(child=>!found.some(other=>other.pid!==child.pid&&within(child.pid,other.pid,current.byPid))).sort((a,b)=>a.pid-b.pid);
  };
  const complete=new Map<number,number>();
  for(const subject of subjects){const owned=current.owned.get(subject.pid)??[];if(owned.length&&owned.every(row=>row.nonresidentKilobytes!==undefined))complete.set(subject.pid,Math.floor(owned.reduce((sum,row)=>sum+row.memoryKilobytes,0)/1024));}
  const candidates=subjects.filter(subject=>probe!==undefined&&subject.capMegabytes!==undefined&&subject.canCancel&&!complete.has(subject.pid)).sort((a,b)=>a.pid-b.pid);
  const count=Math.min(policy.capProbeMaximum,candidates.length),due=Array.from({length:count},(_,index)=>candidates[(probeCursor+index)%candidates.length]!);
  if(candidates.length)probeCursor=(probeCursor+count)%candidates.length;
  const live=new Set(subjects.map(subject=>subject.id));
  for(const id of[...footprints.keys()])if(!live.has(id))footprints.delete(id);
  const pending=await Promise.all(due.map(async subject=>{
   const children=nested(subject),owned=current.owned.get(subject.pid)??[],scope=signature(owned)+"/"+children.map(child=>child.id).join("|");
   let known=footprints.get(subject.id);
   if(known&&known.scope!==scope){footprints.delete(subject.id);known=undefined;}
   if(children.length&&(!owned.length||owned.some(row=>!row.start)||children.some(child=>!child.start||current.byPid.get(child.pid)?.start!==child.start))){footprints.delete(subject.id);return undefined;}
   const near=subject.ceiling!==undefined&&Math.max(subject.megabytes,known?.megabytes??0)*10000>=subject.ceiling.megabytes*policy.ceilingNearBasisPoints;
   if(known!==undefined&&!near&&now>=known.atMs&&now-known.atMs<policy.capMilliseconds)return undefined;
   const megabytes=await probe!(subject.pid,children.length?{excluded:new Set(children.map(child=>child.pid))}:undefined).catch(()=>null);
   return {subject,children,scope,megabytes};
  }));
  const probes=pending.filter((entry):entry is NonNullable<typeof entry>=>entry!==undefined);
  const refreshed=probes.some(entry=>entry.children.length)?await ports.table().catch(()=>[]):[];
  const after=owners(refreshed);
  for(const {subject,children,scope,megabytes} of probes){
   const owned=after.owned.get(subject.pid)??[];
   const valid=children.length===0||owned.length>0&&owned.every(row=>!!row.start)&&signature(owned)===signature(current.owned.get(subject.pid)??[])&&children.every(child=>after.byPid.get(child.pid)?.start===child.start&&within(child.pid,subject.pid,after.byPid));
   if(!valid){footprints.delete(subject.id);continue;}
   if(megabytes!==null)footprints.set(subject.id,{atMs:now,megabytes,scope});
  }
  return subjects.map(subject=>{
   const charged=complete.get(subject.pid);if(charged!==undefined){footprints.delete(subject.id);return {...subject,megabytes:charged};}
   const known=footprints.get(subject.id),children=nested(subject),scope=signature(current.owned.get(subject.pid)??[])+"/"+children.map(child=>child.id).join("|");
   if(known&&known.scope!==scope){footprints.delete(subject.id);return subject;}
   return known!==undefined&&known.megabytes>subject.megabytes?{...subject,megabytes:known.megabytes}:subject;
  });
 };
'''+s[b:]
old='await measure(flagUnadmitted(rows,'
assert s.count(old)==1
s=s.replace(old,'await measure(rows,flagUnadmitted(rows,',1)
(ticket/"warden-candidate.patch").write_text("".join(difflib.unified_diff(original.splitlines(keepends=True),s.splitlines(keepends=True),fromfile="warden-loop",tofile="warden-loop-candidate")))
pattern=re.compile(r"(?P<q>[\"'])(?P<path>\.{1,2}/[^\"']+)(?P=q)")
def absolute(m):
 return m.group('q')+(source.parent/m.group('path')).resolve().as_uri()+m.group('q')
s=pattern.sub(absolute,s)
out=ticket/'🗑️generated'/'warden-candidate.ts';out.parent.mkdir(exist_ok=True);out.write_text(s)
print(out)
