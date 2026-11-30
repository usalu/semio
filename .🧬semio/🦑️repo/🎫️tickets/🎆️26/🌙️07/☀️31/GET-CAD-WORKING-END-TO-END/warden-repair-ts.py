"""Patches the pure warden module for the memory repair (one-off, kept as the record of the change)."""
import glob

HOST = glob.glob("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity")[0]
PATH = HOST + "/🛡️warden/🟦️.ts"
text = open(PATH, encoding="utf-8").read()


def sub(old, new, count=1):
    global text
    found = text.count(old)
    assert found == count, (found, count, old[:120])
    text = text.replace(old, new)


sub('capMegabytes?:number;capCritical?:boolean;lastResort?:boolean;ceiling?:"unit";source?:string}>;', 'capMegabytes?:number;capBasisPoints?:number;capCritical?:boolean;lastResort?:boolean;ceiling?:"unit";admission?:number;standalone?:boolean;source?:string}>;')
sub('swapFileMegabytes?:number;intervalMilliseconds?:number}>;', 'swapFileMegabytes?:number;intervalMilliseconds?:number;swapGrowthMegabytesPerMinute?:number|null}>;')
sub('capMegabytes?:number;capCritical?:boolean;lastResort?:boolean;keepsProgress?:boolean;ceiling?:HostWardenCeilingV1;suspensions?:number;', 'capMegabytes?:number;capBasisPoints?:number;capCritical?:boolean;lastResort?:boolean;keepsProgress?:boolean;admission?:number;unadmitted?:"claiming"|"refused";ceiling?:HostWardenCeilingV1;suspensions?:number;')
sub('|"swap-free"|"grant";', '|"swap-free"|"grant"|"swap-growth";')
sub('the OS pressure (warn, critical) or the swap-out rate. */', 'the OS pressure (warn, critical), the swap-out rate or the growth of the swap. */')
sub('"guard"|"danger"|"overdue"|"limit"|"calm"|"cap"|"ceiling"', '"guard"|"danger"|"overdue"|"limit"|"calm"|"cap"|"ceiling"|"unadmitted"', 3)

sub('capOf=(subject:HostWardenSubjectV1):number=>subject.grantMegabytes===undefined?Math.min(subject.capMegabytes!,Math.floor(total*policy.capMaximumBasisPoints/10000)):Math.floor(total*policy.capMaximumBasisPoints/10000);',
    'capOf=(subject:HostWardenSubjectV1):number=>subject.grantMegabytes===undefined?Math.min(subject.capMegabytes!,Math.floor(total*policy.capMaximumBasisPoints/10000),subject.capBasisPoints===undefined?Infinity:Math.floor(total*subject.capBasisPoints/10000)):Math.floor(total*policy.capMaximumBasisPoints/10000);')
sub('room=Math.min(free+growable,Math.floor(total*policy.swapRoomMaximumBasisPoints/10000));', 'room=Math.min(free+growable,Math.floor(total*policy.swapRoomMaximumBasisPoints/10000),policy.swapRoomMaximumMegabytes);')

sub('''  const kind=kinds.find(candidate=>pattern(candidate.text).test(row.command))?.kind;
  if(kind!==undefined)found.set(row.pid,{row,kind});
 }
''', '''  const kind=kinds.find(candidate=>pattern(candidate.text).test(row.command))?.kind;
  if(kind!==undefined)found.set(row.pid,{row,kind});
 }
 for(const [pid,{row,kind}] of[...found])if(kind.standalone===true&&chain(row).slice(1).some(link=>found.has(link.pid)))found.delete(pid);
''')
sub('...kind.capMegabytes===undefined?{}:{capMegabytes:kind.capMegabytes},...kind.capCritical===true', '...kind.capMegabytes===undefined?{}:{capMegabytes:kind.capMegabytes},...kind.capBasisPoints===undefined?{}:{capBasisPoints:kind.capBasisPoints},...kind.admission===undefined?{}:{admission:kind.admission},...kind.capCritical===true')

sub('const order=(left:HostWardenSubjectV1,right:HostWardenSubjectV1):number=>', 'const order=(left:HostWardenSubjectV1,right:HostWardenSubjectV1):number=>')
sub('''/** 🎯️ The order the danger cancel takes its victims, the first is cancelled first: a last-resort subject (the stage that owns a whole build tree: its own cancel frees next to nothing and costs the whole stage with a bare SIGTERM, while its workers are cancelled and requeued by their owner) after everything else, then whatever is not sheltered ({@link sheltered}, inside its grant) before what is, then the subject furthest above its grant, then whatever is not a declared final link ({@link heavy}), then the largest (a subject over its cap or ceiling is cancelled before this order applies; a small young step never goes before a large process, it frees too little and costs a retry), then a suspended one before a running one, then the cheapest to lose ({@link order}). */
const dearer=(left:HostWardenSubjectV1,right:HostWardenSubjectV1):number=>Number(left.lastResort===true)-Number(right.lastResort===true)||Number(sheltered(left))-Number(sheltered(right))||excess(right)-excess(left)||Number(heavy(left))-Number(heavy(right))||right.megabytes-left.megabytes||Number(right.suspended)-Number(left.suspended)||order(left,right);''',
    '''/** 🎯️ The order the danger cancel takes its victims, the first is cancelled first: a last-resort subject (the stage that owns a whole build tree: its own cancel frees next to nothing and costs the whole stage with a bare SIGTERM, while its workers are cancelled and requeued by their owner) after everything else, then whatever is not sheltered ({@link sheltered}, inside its grant) before what is, then the memory the end really frees, largest first (the footprint the kernel charges the whole tree, compressed memory and linkers included: a declared final link or a subject above its grant gets no preference, the panel of the OS costs more than a retry), then a suspended one before a running one (it keeps its compressed memory), then the cheapest to lose ({@link order}). */
const dearer=(left:HostWardenSubjectV1,right:HostWardenSubjectV1):number=>Number(left.lastResort===true)-Number(right.lastResort===true)||Number(sheltered(left))-Number(sheltered(right))||right.megabytes-left.megabytes||Number(right.suspended)-Number(left.suspended)||order(left,right);''')

sub('const kills=(subject:HostWardenSubjectV1):boolean=>subject.canCancel&&subject.keepsProgress!==true,', 'const kills=(subject:HostWardenSubjectV1):boolean=>subject.canCancel&&subject.keepsProgress!==true&&subject.megabytes>=policy.victimMinimumMegabytes,')
sub('const room=headroomHostWardenV1(policy,host),headroom=room.headroomMegabytes,deep=swapDepthHostWardenV1(policy,host),pressure=host.pressure==="critical"?2:host.pressure==="warn"?1:0;',
    'const room=headroomHostWardenV1(policy,host),headroom=room.headroomMegabytes,deep=swapDepthHostWardenV1(policy,host),pressure=host.pressure==="critical"?2:host.pressure==="warn"?1:0,growing=host.swapGrowthMegabytesPerMinute!==undefined&&host.swapGrowthMegabytesPerMinute!==null&&host.swapGrowthMegabytesPerMinute>=policy.swapGrowthGuardMegabytesPerMinute;')
sub('deep.depth===0&&pressure===0;\n', 'deep.depth===0&&pressure===0&&!growing;\n')
sub('const roomy=available>=guard&&(headroom===null||headroom>=room.headroomGuardMegabytes)&&deep.depth<2,severe=available<danger||(headroom!==null&&headroom<room.headroomDangerMegabytes)||(deep.depth===2&&available<guard)||acute;',
    'const roomy=pressure<2&&available>=guard&&(headroom===null||headroom>=room.headroomGuardMegabytes)&&deep.depth<2,severe=available<danger||(headroom!==null&&headroom<room.headroomDangerMegabytes)||(deep.depth===2&&available<guard)||acute||pressure===2;')
sub('||pressure>=1||deep.compressed>=1||((swapWorked||deep.depth>=1)&&available<resume)?"guard":"calm"', '||pressure>=1||deep.compressed>=1||((swapWorked||growing||deep.depth>=1)&&available<resume)?"guard":"calm"')
sub(':deep.depth>=1&&available<resume&&deep.source!==null?deep.source:"swap";', ':deep.depth>=1&&available<resume&&deep.source!==null?deep.source:growing&&!swapWorked?"swap-growth":"swap";')
sub('const quiet=pressure<2&&available>=guard&&!(headroom!==null&&headroom<room.headroomGuardMegabytes)&&!swapWorked;', 'const quiet=pressure<2&&available>=guard&&!(headroom!==null&&headroom<room.headroomGuardMegabytes)&&!swapWorked&&!growing;')
sub('const held=(acute||!severe&&(pressure>=1||deep.compressed>=1))?policy.pressureDeficitMegabytes:0', 'const held=(acute||pressure===2||!severe&&(pressure>=1||deep.compressed>=1))?policy.pressureDeficitMegabytes:0')
sub('const damped=(subject:HostWardenSubjectV1):boolean=>!(level==="danger"&&severe)&&((subject.suspensions??0)>=policy.flapMaximumSuspensions||(subject.resumedSeconds!==undefined&&subject.resumedSeconds<policy.resumeHoldSeconds));',
    'const damped=(subject:HostWardenSubjectV1):boolean=>(subject.suspensions??0)>=policy.flapMaximumSuspensions||(subject.resumedSeconds!==undefined&&subject.resumedSeconds<policy.resumeHoldSeconds),suspendable=(subject:HostWardenSubjectV1):boolean=>canPause(subject)&&subject.megabytes>=policy.victimMinimumMegabytes&&subject.megabytes<=policy.suspendFootprintMaximumMegabytes;')
sub('const cancel=(subject:HostWardenSubjectV1,reason:"danger"|"overdue"|"limit"):void=>', 'const cancel=(subject:HostWardenSubjectV1,reason:"danger"|"overdue"|"limit"|"unadmitted"):void=>')
sub('const mayCancel=available<guard||swapBusy;', 'const mayCancel=available<guard||swapBusy||pressure===2;')

sub(' const cancelled:HostWardenSubjectV1[]=[];\n', ''' const cancelled:HostWardenSubjectV1[]=[];
 for(const subject of subjects.filter(candidate=>candidate.unadmitted!==undefined&&candidate.canCancel&&!acted.has(candidate.id)&&(candidate.unadmitted==="refused"||level==="danger")).sort((left,right)=>left.elapsedSeconds-right.elapsedSeconds||right.megabytes-left.megabytes||left.pid-right.pid)){
  if(cancels>=policy.maximumCancelsPerTick)break;
  cancel(subject,"unadmitted");cancelled.push(subject);
 }
''')

sub('''  const pausable=subjects.filter(canPause),paused=(subject:HostWardenSubjectV1):boolean=>subject.suspended&&subject.suspendedSeconds>=policy.pauseDeadlineSeconds,pausingFailed=pausable.every(paused);
  const eligible=(subject:HostWardenSubjectV1):boolean=>subject.held!==true&&(subject.canSuspend?paused(subject):pausingFailed),unshelteredWaiting=subjects.some(subject=>!sheltered(subject)&&kills(subject)&&!acted.has(subject.id)&&!eligible(subject));
  const candidates=subjects.filter(subject=>kills(subject)&&!acted.has(subject.id)&&eligible(subject)&&!(roomy&&sheltered(subject))&&!(sheltered(subject)&&unshelteredWaiting)).sort(dearer);''',
    '''  const candidates=subjects.filter(subject=>kills(subject)&&!acted.has(subject.id)&&subject.held!==true&&!(roomy&&sheltered(subject))).sort(dearer);''')
sub('if(level!=="calm"&&(!quiet||crossed.length>0)){', 'if(level==="guard"&&(!quiet||crossed.length>0)){')
sub('if(kept.has(subject.id)||!canPause(subject)||damped(subject))continue;', 'if(kept.has(subject.id)||!suspendable(subject)||damped(subject))continue;')

sub('''/** 🔁️ Whether the warden cancelled a process for the memory the host lacked (`danger`, `overdue`, `guard`, `calm`), which a calm host cures, and not for a cap or a ceiling of its own, which a retry reproduces. */
export function hostWardenCancelRetryableV1(records:readonly Pick<HostWardenCancelV1,"reason">[]):boolean{
 return records.length>0&&records.every(record=>record.reason!=="cap"&&record.reason!=="ceiling");
}''', '''/** 🔁️ Whether the warden cancelled a process for the memory the host lacked (`danger`, `overdue`, `guard`, `calm`), which a calm host cures, and not for a cap or a ceiling of its own, nor for running without a capacity grant (`unadmitted`), which a retry reproduces. */
export function hostWardenCancelRetryableV1(records:readonly Pick<HostWardenCancelV1,"reason">[]):boolean{
 return records.length>0&&records.every(record=>record.reason!=="cap"&&record.reason!=="ceiling"&&record.reason!=="unadmitted");
}''')

sub('''/** 🌐️ What every process outside the subjects holds''', '''/** 🛂️ The roots of heavy trees that run without a grant of the capacity gate: a subject of a kind with `admission` that has no process among its ancestors holding a live grant (`grants`, by pid) and no subject with `admission` among its ancestors (the tree is admitted, or refused, at its topmost heavy process), and that is not itself a grant holder. The loop claims a grant for them at the same queue and ends what the host cannot carry. Pure, sorted by pid.
 * @see ./🧬️schema/🔣️.json (`unadmittedClaimSeconds`) */
export function unadmittedWardenRootsV1(rows:readonly HostWardenRowV1[],subjects:readonly HostWardenSubjectV1[],grants:readonly Pick<HostWardenGrantV1,"pid">[]):readonly HostWardenSubjectV1[]{
 const byPid=new Map(rows.map(row=>[row.pid,row] as const)),granted=new Set(grants.map(grant=>grant.pid)),heavy=new Set(subjects.filter(subject=>subject.admission!==undefined).map(subject=>subject.pid));
 return subjects.filter(subject=>{
  if(subject.admission===undefined||granted.has(subject.pid))return false;
  const seen=new Set<number>([subject.pid]);
  for(let at=byPid.get(subject.parent??byPid.get(subject.pid)?.parent??0);at!==undefined&&!seen.has(at.pid)&&at.pid>1&&seen.size<256;at=byPid.get(at.parent)){
   if(granted.has(at.pid)||heavy.has(at.pid))return false;
   seen.add(at.pid);
  }
  return true;
 }).sort((left,right)=>left.pid-right.pid);
}

/** 🌐️ What every process outside the subjects holds''')
sub('''/** 🧯️ The message that ends a build whose processes the warden cancelled''', '''/** 🧯️ The message that ends a build whose processes the warden cancelled''')
open(PATH, "w", encoding="utf-8").write(text)
print("ok")
