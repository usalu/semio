import {readFile,writeFile,mkdir} from 'node:fs/promises';import {dirname,join,resolve} from 'node:path';import {fileURLToPath} from 'node:url';
const ticket=dirname(fileURLToPath(import.meta.url)),out=join(ticket,'🗑️generated');await mkdir(out,{recursive:true});
let prefix=await readFile(join(ticket,'xml-retire-transfer-harness.rs'),'utf8');prefix=prefix.split('use codec::cursor::{CursorRetireRecord')[0];
const cursor=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️document-cursor/🦀️.rs');
prefix=prefix.replace('"__OVERLAY_PATH__"',JSON.stringify(cursor));
const row=JSON.parse(await readFile(join(ticket,'svg-cursor-allocation.json'),'utf8'));
const suffix=`
use std::alloc::{GlobalAlloc,Layout,System};use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Meter;static ENABLED:AtomicBool=AtomicBool::new(false);static ALLOCS:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Meter{
 unsafe fn alloc(&self,l:Layout)->*mut u8{if ENABLED.load(Ordering::Relaxed){ALLOCS.fetch_add(1,Ordering::Relaxed);}unsafe{System.alloc(l)}}
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}
 unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{if ENABLED.load(Ordering::Relaxed){ALLOCS.fetch_add(1,Ordering::Relaxed);}unsafe{System.realloc(p,l,n)}}
}
#[global_allocator] static ALLOCATOR:Meter=Meter;
#[test] fn actual_cursor_steps_allocate_without_a_physical_effect(){
 let mut cursor=codec::cursor::XmlDocumentCursor::new(${JSON.stringify(row.source)}.to_owned());let mut observed=0;let mut turns=0;
 loop{ALLOCS.store(0,Ordering::Relaxed);ENABLED.store(true,Ordering::Relaxed);let result=cursor.advance(${row.budget});ENABLED.store(false,Ordering::Relaxed);observed+=ALLOCS.load(Ordering::Relaxed);turns+=1;
 match result.unwrap(){codec::cursor::XmlCursorStep::More=>{},codec::cursor::XmlCursorStep::Complete(_)=>break}assert!(turns<1000);
 }
 assert!(observed>0);println!("observed allocations: {observed}");
}
`;
await writeFile(join(out,'svg-cursor-allocation.rs'),prefix+suffix);
