import { readFile,writeFile,mkdir } from 'node:fs/promises';
import { dirname,join } from 'node:path';
import { fileURLToPath } from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url));
const file=join(process.cwd(),'🧰️framework/🔨️modules/🌱️value/♻️retirement/📋️collection/🦀️.rs');
const source=await readFile(file,'utf8');
const start=source.indexOf('RetireOwned for Vec<T>');
const signature='fn retirement_ready(&self)->bool{self.iter().all(RetireOwned::retirement_ready)}';
if(start<0||source.indexOf(signature,start)<0)throw Error('Vec readiness implementation changed');
const rows=JSON.parse(await readFile(join(ticket,'xml-retirement-readiness.json'),'utf8')).cases;
const cases=rows.map(({size,fail_at,visits,ready})=>`(${size},${fail_at===null?'None':`Some(${fail_at})`},${visits},${ready})`).join(',');
const rust=`
use std::sync::atomic::{AtomicUsize,Ordering};
static VISITS:AtomicUsize=AtomicUsize::new(0);
trait RetireOwned{fn retirement_ready(&self)->bool;}
struct Probe(bool);
impl RetireOwned for Probe{fn retirement_ready(&self)->bool{VISITS.fetch_add(1,Ordering::Relaxed);self.0}}
struct Owner(Vec<Probe>);
impl Owner{fn iter(&self)->std::slice::Iter<'_,Probe>{self.0.iter()}${signature}}
#[test] fn fixture_counts_actual_collection_readiness(){
    for (size,fail_at,visits,ready) in [${cases}]{
        let owner=Owner((0..size).map(|i|Probe(Some(i)!=fail_at)).collect());
        VISITS.store(0,Ordering::Relaxed);
        assert_eq!(owner.retirement_ready(),ready);
        assert_eq!(VISITS.load(Ordering::Relaxed),visits);
    }
}
`;
const out=join(ticket,'🗑️generated');await mkdir(out,{recursive:true});await writeFile(join(out,'xml-retirement-readiness.rs'),rust);
