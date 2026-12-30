from pathlib import Path
import json,sqlite3,subprocess
r=Path.cwd();ticket=r/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END';rows=json.loads((ticket/'🔣️copy-member-refusal.json').read_text())
s=(r/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs').read_text();a=s.index('        let mut entry = self.entry.take()',s.index('pub fn take_ingress('));b=s.index('        if let Err(fault) = pages.seal()',a);body=s[a:b]
source=r'''use std::sync::atomic::{AtomicUsize,Ordering};static DROPS:AtomicUsize=AtomicUsize::new(0);const DOCUMENT_LOAD_FAILED_CODE:u8=0;
fn document_load_fault(_:u8,s:&'static str)->&'static str{s}
struct Entry{envelope_pack:Vec<u8>,identity:Vec<u8>} impl Drop for Entry{fn drop(&mut self){DROPS.fetch_add(1,Ordering::SeqCst);}}
struct Test{entry:Option<Entry>,pages:Option<()>} impl Test{fn empty_ingress(){} fn take(&mut self)->Result<(),(&'static str,())>{BODY Ok(())}}
fn main(){ROWS}'''
checks=[];db=sqlite3.connect(':memory:')
for row in rows:
 v=lambda x:str(x).lower()
 oracle=db.execute('select ?1 and ?2=0 or ?1 and ?3',(int(row['entry']),int(row['pages']),int(row['payload']))).fetchone()[0];assert bool(oracle)==row['retained']
 check='{DROPS.store(0,Ordering::SeqCst);let mut x=Test{entry:ENTRY,pages:PAGES};let ptr=x.entry.as_ref().map(|e|e.identity.as_ptr());let result=x.take();assert_eq!(result.is_ok(),ALLOWED,"LABEL");assert_eq!(x.entry.is_some(),RETAINED,"LABEL");if RETAINED{assert_eq!(x.entry.as_ref().unwrap().identity.as_ptr(),ptr.unwrap(),"LABEL");assert_eq!(DROPS.load(Ordering::SeqCst),0,"LABEL");}}'
 checks.append(check.replace('ENTRY','Some(Entry{envelope_pack:vec![1],identity:vec![7;128]})' if row['entry'] and row['payload'] else 'Some(Entry{envelope_pack:vec![],identity:vec![7;128]})' if row['entry'] else 'None').replace('PAGES','Some(())' if row['pages'] else 'None').replace('ALLOWED',v(row['allowed'])).replace('RETAINED',v(row['retained'])).replace('LABEL',row['label']))
program=source.replace('BODY',body).replace('ROWS',''.join(checks));out=ticket/'🗑️generated/28/copy-member-refusal';out.mkdir(parents=True,exist_ok=True);rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=program,text=True,check=True,timeout=12);subprocess.run([str(out/'check')],check=True,timeout=5);print('actual member refusal source preserves owner identity; SQLite agrees')
