import os,shutil,sys
R='/private/tmp/l2';F='🧰️framework/🔨️modules/'
S='/private/tmp/claude-501/s/410251243752/scratchpad/before'
edit={F+'🧵️job/🦀️.rs':None,F+'🧵️job/👷️worker/🎟️authority/🦀️.rs':None,F+'🧵️job/👷️worker/🏁️outcome-and-rejection/🦀️.rs':None,F+'🎭️actor/⏱️scheduler-and-scene/🦀️.rs':None,F+'🎭️actor/🏛️kernel-core/🦀️.rs':None}
def rep(s,a,b,n=1):
    c=s.count(a)
    assert c==n,(a,c)
    return s.replace(a,b)
out={}
for p in edit:
    s=open(os.path.join(R,p),encoding='utf-8').read()
    if p.endswith('🧵️job/🦀️.rs'):
        s=rep(s,'#[path="📬️outcome/👷️worker/🦀️.rs"]','#[path="🧮️totals/🦀️.rs"]\nmod retained_totals;\npub use retained_totals::RetainedCloneTotal;\n#[path="📬️outcome/👷️worker/🦀️.rs"]')
    elif '🎟️authority' in p:
        s=rep(s,'    retained_progress:RetainedCloneProgress,\n','    retained_progress:RetainedCloneTotal,\n')
        s=rep(s,'pub fn retained_progress(&self)->RetainedCloneProgress{self.original.retained_progress()}','pub fn retained_progress(&self)->RetainedCloneTotal{self.original.retained_progress()}')
        s=rep(s,'pub fn retained_progress(&self)->RetainedCloneProgress{self.retained_progress}','pub fn retained_progress(&self)->RetainedCloneTotal{self.retained_progress}')
        s=rep(s,'std::ptr::addr_of_mut!((*target).retained_progress).write(RetainedCloneProgress::default());','std::ptr::addr_of_mut!((*target).retained_progress).write(RetainedCloneTotal::default());')
        s=rep(s,'let cumulative=self.retained_progress.checked_add(progress);','self.retained_progress=self.retained_progress.add(progress);')
        a=s.index('let terminal=match result{Ok(terminal)=>terminal,Err(failure)=>{match cumulative')
        b=s.index('self.retained_receipt_pending=true;Ok(terminal)',a)
        s=s[:a]+'let terminal=match result{Ok(terminal)=>terminal,Err(failure)=>{self.retained_receipt_pending=false;return Err(failure)}};'+s[b:]
    elif 'outcome-and-rejection' in p:
        s=rep(s,'pub fn retained_progress(&self)->RetainedCloneProgress{self.authority','pub fn retained_progress(&self)->crate::RetainedCloneTotal{self.authority')
    elif 'scheduler-and-scene' in p:
        s=rep(s,'actual_received_spent:semio_framework_value::RetainedCloneProgress,','actual_received_spent:semio_framework_job::RetainedCloneTotal,')
    else:
        s=rep(s,'match entry.actual_received_spent.checked_add(returned.spent){Ok(spent)=>entry.actual_received_spent=spent,Err(_)=>{entry.refused_return=Some(returned);return Err(KernelError::InvalidRetainedReceipt)}}','entry.actual_received_spent=entry.actual_received_spent.add(returned.spent);')
        s=rep(s,'Option<(semio_framework_value::RetainedCloneProgress,Option<&retained_turn::OriginalActorGuestReturn>)>','Option<(semio_framework_job::RetainedCloneTotal,Option<&retained_turn::OriginalActorGuestReturn>)>')
    out[p]=s
D=F+'🧵️job/🧮️totals/'
new={D+'🦀️.rs':'''use semio_framework_value::RetainedCloneProgress;

/// 🧮️ What an owner that outlives its turns has spent since it began: 64 bits on every target, so a 32-bit address space never ends a long session. Turn limits stay with `RetainedCloneProgress` and its grant.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct RetainedCloneTotal{pub copied_items:u64,pub copied_bytes:u64,pub retained_capacity_bytes:u64,pub released_bytes:u64}

impl RetainedCloneTotal{
    /// ➕️ Adds one turn's receipt.
    #[must_use]
    pub fn add(self,turn:RetainedCloneProgress)->Self{
        let add=|total:u64,part:usize|total.saturating_add(part as u64);
        Self{copied_items:add(self.copied_items,turn.copied_items),copied_bytes:add(self.copied_bytes,turn.copied_bytes),retained_capacity_bytes:add(self.retained_capacity_bytes,turn.retained_capacity_bytes),released_bytes:add(self.released_bytes,turn.released_bytes)}
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
''',
D+'🧫️fixtures/🧮️totals.json':'''{
  "turnBytesLimit": 1048576,
  "cases": [
    { "name": "unused loans leave nothing", "turns": 100000, "copiedBytesPerTurn": 0, "total": 0 },
    { "name": "ten gibibytes copied outlive a 32-bit address space", "turns": 10240, "copiedBytesPerTurn": 1048576, "total": 10737418240 },
    { "name": "one byte past the 32-bit maximum", "turns": 4097, "copiedBytesPerTurn": 1048575, "total": 4296011775 }
  ],
  "refusedTurnBytes": 1048577
}
''',
D+'🧪️tests/🦀️.rs':'''use super::RetainedCloneTotal;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};

/// ⚖️ Lifetime totals pass the 32-bit maximum while one turn above its grant is still refused.
#[test]
fn lifetime_totals_outlive_32_bits(){
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🧮️totals.json")).unwrap();
    let number=|value:&serde_json::Value|value.as_u64().unwrap();
    for case in law["cases"].as_array().unwrap(){
        let turn=RetainedCloneProgress{copied_bytes:number(&case["copiedBytesPerTurn"]) as usize,..Default::default()};
        let total=(0..number(&case["turns"])).fold(RetainedCloneTotal::default(),|total,_|total.add(turn));
        assert_eq!(total.copied_bytes,number(&case["total"]),"{}",case["name"]);
        assert_eq!(u128::from(total.copied_bytes),u128::from(number(&case["turns"]))*u128::from(number(&case["copiedBytesPerTurn"])));
    }
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:number(&law["turnBytesLimit"]) as usize,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    assert!(!RetainedCloneProgress{copied_bytes:number(&law["refusedTurnBytes"]) as usize,..Default::default()}.fits(grant));
}
'''}
for p,s in out.items():
    os.makedirs(os.path.join(S,os.path.dirname(p)),exist_ok=True);shutil.copy(os.path.join(R,p),os.path.join(S,p))
    open(os.path.join(R,p),'w',encoding='utf-8').write(s)
for p,s in new.items():
    assert not os.path.exists(os.path.join(R,p)),p
    os.makedirs(os.path.dirname(os.path.join(R,p)),exist_ok=True);open(os.path.join(R,p),'w',encoding='utf-8').write(s)
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/lifetime-totals-u64.patch'
import difflib
d=[]
for p in list(out)+list(new):
    a=open(os.path.join(S,p),encoding='utf-8').read() if p in out else ''
    b=open(os.path.join(R,p),encoding='utf-8').read()
    d+=list(difflib.unified_diff(a.splitlines(True),b.splitlines(True),('a/'+p) if a else '/dev/null','b/'+p))
open(T,'w',encoding='utf-8').write(''.join(x if x.endswith('\n') else x+'\n\\ No newline at end of file\n' for x in d))
print(len(out),len(new))
