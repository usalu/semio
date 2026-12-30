const a=require("node:assert/strict"), f=require("node:fs"), p=require("node:path"),{spawnSync}=require("node:child_process");
const data=JSON.parse(f.readFileSync(p.join(__dirname,"outline-cursor-vectors.json"),"utf8"));
const directory=p.join(__dirname,"🗑️generated"),source=p.join(directory,"outline-cursor-control.rs");
const executable=p.join(directory,process.platform==="win32"?"outline-cursor-control.exe":"outline-cursor-control");
const tests=`
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
static DENY: AtomicUsize = AtomicUsize::new(0);
struct Fault;
unsafe impl GlobalAlloc for Fault {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size()==DENY.load(Ordering::Relaxed) { std::ptr::null_mut() }
        else { unsafe {System.alloc(layout)} }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) { unsafe {System.dealloc(pointer,layout)} }
}
#[global_allocator]
static ALLOC: Fault = Fault;
const OWNER: Owner = Owner { document: 1, revision: 1 };
fn chain(depth:usize)->Item {
    Item { children: if depth > 1 { vec![chain(depth-1)] } else { Vec::new() } }
}
fn check(id:&str,width:usize,depth:usize,cap:u32,count:usize,limited:bool,work:usize){
    let source=(0..width).map(|_|chain(depth)).collect::<Vec<_>>();
    let mut index=Index::new(OWNER,cap);
    let mut measured=0;
    let mut retained=0;
    loop {
        let amount=index.height;
        let old_rows=index.rows.len();
        let old_next=index.frames[amount-1].next;
        assert_eq!(index.advance(OWNER,&source,amount-1,usize::MAX),Turn::Need{spent:0,work:amount,bytes:0});
        let mut turn=index.advance(OWNER,&source,amount,0);
        if let Turn::Need{spent,work,bytes}=turn {
            assert_eq!(spent,amount);
            assert_eq!(work,amount);
            assert_eq!(index.rows.len(),old_rows);
            assert_eq!(index.frames[amount-1].next,old_next);
            assert!(bytes>0);
            assert_eq!(index.advance(OWNER,&source,amount,bytes-1),turn);
            turn=index.advance(OWNER,&source,amount,bytes);
        }
        match turn {
            Turn::Advanced{work,retained:added}=>{measured+=work;retained+=added;}
            Turn::Finished{work,limited:observed}=>{measured+=work;assert_eq!(observed,limited,"{id}");break;}
            other=>panic!("unexpected turn for {id}: {other:?}"),
        }
    }
    assert_eq!((index.rows.len(),measured),(count,work),"{id}");
    assert_eq!(retained,index.rows.capacity()*8,"{id}");
    assert_eq!(index.advance(OWNER,&source,0,0),Turn::Finished{work:0,limited});
    if count>0 {
        let (path,start)=index.path(OWNER,count-1).unwrap();
        assert_eq!(path[start],((count-1)/depth) as u32,"{id}");
        assert_eq!(path.len()-start,(count-1)%depth+1,"{id}");
    }
}
fn fault(){
    let source=[Item::default()];
    let mut index=Index::new(OWNER,1);
    let other=Owner{document:1,revision:2};
    assert_eq!(index.advance(other,&source,1,8),Turn::DifferentOwner);
    assert_eq!(index.advance(OWNER,&source,1,0),Turn::Need{spent:1,work:1,bytes:8});
    DENY.store(8,Ordering::Relaxed);
    let result=index.advance(OWNER,&source,1,8);
    DENY.store(0,Ordering::Relaxed);
    assert_eq!(result,Turn::AllocationFailed{work:1});
    assert_eq!(index.rows.len(),0);
    assert_eq!(index.frames[0].next,0);
    assert_eq!(index.advance(OWNER,&source,1,8),Turn::Advanced{work:1,retained:8});
    assert!(index.path(other,0).is_none());
}
fn main(){
    ${data.map(x=>'check('+JSON.stringify(x.name)+','+[x.width,x.depth,x.cap,x.rows,x.limited,x.cost].join(',')+');').join('\n    ')}
    fault();
    println!("${data.length} exact step/accounting cases and allocation refusal/retry passed");
}
`;
f.writeFileSync(source,f.readFileSync(p.join(__dirname,"outline-cursor.rs"),"utf8")+"\n"+tests);
for(const [command,args] of [["rustup",["run","nightly-2026-07-20","rustc","--edition=2021",source,"-o",executable]],[executable,[]],["rustup",["run","nightly-2026-07-20","rustc","--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","--edition=2021","-Awarnings",source,"-o",p.join(directory,"outline-cursor-control.rmeta")]]]){
    const result=spawnSync(command,args,{stdio:"inherit"});
    if(result.status!==0)process.exit(result.status??1);
}
