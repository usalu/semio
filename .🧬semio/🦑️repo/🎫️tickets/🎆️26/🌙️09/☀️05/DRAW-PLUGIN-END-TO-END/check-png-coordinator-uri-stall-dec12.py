"""🔎️ Reproduce the coordinator URI append stall with the actual staged list and effect bank."""
from pathlib import Path
import hashlib
import os
import subprocess
import zipfile

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
out=generated/'png-coordinator-red'
out.mkdir(exist_ok=True)
digest='c7e2f9508907c7a3da4a4a624d85d3502c135f0fb09efea3022192ffeb8f6cda'
with zipfile.ZipFile(generated/'png-uri-custody-coordinator-dec12.zip') as archive:
    coordinated=archive.read('peer/'+digest)
assert hashlib.sha256(coordinated).hexdigest()==digest
coordinated=coordinated.decode()
start=coordinated.index('pub struct PagedPngUriWork')
end=coordinated.index(' pub fn take_output(',start)
body=coordinated[start:end].replace('close:RetainedCloneClose,','').replace('close:Default::default(),','')
body=body.replace('super::original_work::reservation_failure','reservation_failure')
body=body.replace('semio_framework_value_persistent::list::','owned_byte_list::list::')
old=(ticket/'check-png-owned-uri-dec12.py').read_text().split("head=r'''",1)[1].split("'''",1)[0]
old=old.replace(' fn retained_bytes_mut(', ' fn retained_bytes(&self)->&PagedList<u8,N>{&self.bytes}\n fn retained_bytes_mut(')
old+='''
use std::cmp::max;
type Bytes = PagedBytes<{usize::MAX}>;
struct UriData { source: Bytes, output: Bytes }
'''
tail=r'''
}
fn turn(worker: &mut PagedPngUriWork, bank: &mut EffectBank, grant: RetainedCloneGrant, work: u64) -> u128 {
    let outcome=bank.run_outcome(grant,work,|effect|{
        let result=worker.advance(4096,effect);
        RetainedWorkOutcome{result,work:effect.performed_work()}
    });
    let _=outcome.result.unwrap();
    let _=bank.take_admitted();
    outcome.work
}
fn main() {
    let grant=RetainedCloneGrant {maximum_items:32, maximum_copy_bytes:65536, maximum_capacity_bytes:65536,
        maximum_release_bytes:65536, maximum_depth:64};
    let mut wallet=EffectBank::new(Wallet::new(grant,1024));
    let mut worker=PagedPngUriWork::new(Bytes::default(),1024).ok().unwrap();
    for _ in 0..15 {
        if worker.data.as_ref().unwrap().output.retained_bytes().has_reserved_slot() {break;}
        assert_eq!(turn(&mut worker,&mut wallet,grant,1),1);
    }
    let quote=worker.data.as_ref().unwrap().output.retained_bytes().push_reserved_source_work_demand().unwrap();
    assert!(quote>1);
    for _ in 0..10 {
        assert_eq!(worker.at,0);
        assert_eq!(turn(&mut worker,&mut wallet,grant,1),0);
    }
    assert_eq!(worker.at,0);
    assert_eq!(turn(&mut worker,&mut wallet,grant,quote),quote as u128);
    assert_eq!(worker.at,1);
    println!("reserved peer output stalled for ten one-unit grants; exact {quote}-unit grant wrote the first prefix byte");
    unsafe {ManuallyDrop::drop(&mut worker.data);}
}
'''
rust=Path('.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
binary=out/'proof'
subprocess.run([str(rust),'--edition=2024','-A','warnings','-C','debuginfo=0',
    '-o',str(binary),'@'+str(generated/'png-cursor-native/deps.rsp'),'-'],
    input=old+body+tail,text=True,check=True,env={**os.environ,'TMPDIR':str(out)})
subprocess.run([str(binary)],check=True)
