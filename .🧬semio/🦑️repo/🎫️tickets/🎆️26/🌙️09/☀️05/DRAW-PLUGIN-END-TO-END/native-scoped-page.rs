//! 📦️ Scope-bound SPB1 page publication for a native folder worker.
use std::io::{self, ErrorKind};
use semio_os_store_sync_native::FolderEventLogStorage;
use semio_framework::{MediaClass,MediaForm,kernel::{Effect,Event,RequestOutcome}};
use std::sync::{Arc,Mutex};

const HEADER: usize = 56;
const PAGE: usize = 65536;
const PAYLOAD: u64 = (PAGE - HEADER) as u64;
const MAXIMUM: u64 = 268435456;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OriginalPageScope { pub actor: u64, pub activation: u64, pub instance: u32, pub operation: u64, pub generation: u64 }

pub struct NativePagePublication<S> { scope: S, size: u64, count: u32, next: Option<u32>, previous: [u8;32], last: Option<u32> }
pub struct NativePageRead<S> { scope: S, size: u64, count: u32, index: u32, next: Option<String> }

/// 🧵️ Submits one owned page operation to the existing bounded native I/O lane.
pub fn submit_page_write<S:Clone+Eq+Send+'static>(pool:&semio_framework_async::WorkerPool,store:Arc<FolderEventLogStorage>,state:Arc<Mutex<Option<NativePagePublication<S>>>>,scope:S,effect:Effect,current:Arc<dyn Fn(&S)->bool+Send+Sync>,cancelled:Arc<dyn Fn()->bool+Send+Sync>,finish:impl FnOnce(io::Result<Event>)+Send+'static)->Result<(),semio_framework_async::WorkerSubmitError>{
    pool.try_submit(semio_framework_async::Lane::Io,Box::new(move||{
        let result=(||{
            if cancelled()||!current(&scope){return Err(io::Error::new(ErrorKind::Interrupted,"native blob scope retired"))}
            let mut slot=state.try_lock().map_err(|_|io::Error::new(ErrorKind::WouldBlock,"native blob publication busy"))?;
            if let Some(publication)=slot.as_mut(){return semio_framework_async::block_on(publication.handle(&scope,effect,&store,&|s|current(s),&||cancelled()))}
            let Effect::BlobWrite{ref bytes,..}=effect else{return Err(invalid("native page handler received a different effect"))};
            let mut publication=NativePagePublication::from_first_page(scope.clone(),bytes)?;
            let answer=semio_framework_async::block_on(publication.handle(&scope,effect,&store,&|s|current(s),&||cancelled()))?;
            *slot=Some(publication);Ok(answer)
        })();
        finish(result);
    }))
}

/// 📥️ Offloads one document-authorized page read to the bounded native I/O lane.
pub fn submit_page_read<S:Eq+Send+'static>(pool:&semio_framework_async::WorkerPool,store:Arc<FolderEventLogStorage>,state:Arc<Mutex<NativePageRead<S>>>,scope:S,effect:Effect,current:Arc<dyn Fn(&S)->bool+Send+Sync>,cancelled:Arc<dyn Fn()->bool+Send+Sync>,finish:impl FnOnce(io::Result<Event>)+Send+'static)->Result<(),semio_framework_async::WorkerSubmitError>{
    pool.try_submit(semio_framework_async::Lane::Io,Box::new(move||{
        let result=state.try_lock().map_err(|_|io::Error::new(ErrorKind::WouldBlock,"native blob read busy")).and_then(|mut reader|reader.handle(&scope,effect,&store,&|s|current(s),&||cancelled()));
        finish(result);
    }))
}

fn invalid(message: &'static str) -> io::Error { io::Error::new(ErrorKind::InvalidData, message) }
fn u32_at(page: &[u8], at: usize) -> u32 { u32::from_be_bytes(page[at..at+4].try_into().unwrap()) }
fn u64_at(page: &[u8], at: usize) -> u64 { u64::from_be_bytes(page[at..at+8].try_into().unwrap()) }
fn active<S:Eq>(scope: &S, expected: &S, current: &impl Fn(&S)->bool, cancelled: &impl Fn()->bool) -> io::Result<()> {
    if scope != expected || cancelled() || !current(expected) { return Err(io::Error::new(ErrorKind::Interrupted,"native blob scope retired")); }
    Ok(())
}

impl<S:Eq> NativePageRead<S> {
    pub fn new(scope: S,size:u64,count:u32,root:String)->io::Result<Self>{
        if size>MAXIMUM || u64::from(count)!=size.div_ceil(PAYLOAD).max(1) || root.len()!=64 || !root.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return Err(invalid("invalid native blob reference"))}
        Ok(Self{scope,size,count,index:0,next:Some(root)})
    }
    pub fn complete(&self)->bool{self.next.is_none()}
    pub fn read(&mut self,scope:&S,requested:&str,store:&FolderEventLogStorage,current:&impl Fn(&S)->bool,cancelled:&impl Fn()->bool)->io::Result<Vec<u8>>{
        active(scope,&self.scope,current,cancelled)?;
        if self.next.as_deref()!=Some(requested){return Err(invalid("native blob page is not authorized"))}
        let mut source=store.open_blob_page_source(requested,&||cancelled()||!current(&self.scope))?.ok_or_else(||io::Error::new(ErrorKind::NotFound,"native blob page missing"))?;
        let seal=source.seal();if !(HEADER..=PAGE).contains(&seal.extent){return Err(invalid("invalid native blob page extent"))}
        let mut page=vec![0;seal.extent];let mut at=0;while at<page.len(){let n=source.read_next(&mut page[at..],&||cancelled()||!current(&self.scope))?;if n==0{return Err(invalid("truncated native blob page"))}at+=n}
        if semio_framework_hash::hash_bytes(&page)!=requested || &page[..4]!=b"SPB1"{return Err(invalid("native blob authentication failed"))}
        let index=u32_at(&page,4);let count=u32_at(&page,8);let size=u64_at(&page,12);let len=u32_at(&page,20) as usize;let offset=u64::from(index).checked_mul(PAYLOAD).ok_or_else(||invalid("invalid page offset"))?;
        if index!=self.index||count!=self.count||size!=self.size||offset>size||len as u64!=(size-offset).min(PAYLOAD)||page.len()!=HEADER+len{return Err(invalid("native blob page differs from its reference"))}
        let next=&page[24..HEADER];let terminal=index+1==count;if terminal!=next.iter().all(|byte|*byte==0){return Err(invalid("invalid native blob link"))}
        if !store.blob_page_source_is_current(requested,seal,&||cancelled()||!current(&self.scope))?{return Err(invalid("native blob page changed"))}
        active(scope,&self.scope,current,cancelled)?;
        self.index+=1;self.next=if terminal{None}else{Some(next.iter().map(|b|format!("{b:02x}")).collect())};Ok(page)
    }
    pub fn handle(&mut self,scope:&S,effect:Effect,store:&FolderEventLogStorage,current:&impl Fn(&S)->bool,cancelled:&impl Fn()->bool)->io::Result<Event>{
        let Effect::BlobLoad{req,hash}=effect else{return Err(invalid("native page handler received a different effect"))};
        Ok(Event::Completed{req,result:RequestOutcome::Ok(self.read(scope,&hash,store,current,cancelled)?)})
    }
}

impl<S:Eq> NativePagePublication<S> {
    pub fn from_first_page(scope: S,page:&[u8])->io::Result<Self>{
        if page.len()<HEADER || page.len()>PAGE || &page[..4]!=b"SPB1" {return Err(invalid("invalid native blob page"))}
        Self::new(scope,u64_at(page,12))
    }
    pub fn new(scope: S, size: u64) -> io::Result<Self> {
        if size > MAXIMUM { return Err(invalid("native blob size exceeds authority")); }
        let count = u32::try_from(size.div_ceil(PAYLOAD).max(1)).map_err(|_| invalid("invalid page count"))?;
        Ok(Self { scope, size, count, next: Some(count-1), previous: [0;32], last: None })
    }
    pub fn complete(&self) -> bool { self.next.is_none() }
    pub fn durable_reference(&self, scope: &S, current: &impl Fn(&S) -> bool, cancelled: &impl Fn() -> bool) -> io::Result<Option<([u8; 32], u64, u32)>> {
        active(scope, &self.scope, current, cancelled)?;
        Ok(self.complete().then_some((self.previous, self.size, self.count)))
    }
    pub async fn put(&mut self, scope: &S, page: &[u8], store: &FolderEventLogStorage, current: &impl Fn(&S)->bool, cancelled: &impl Fn()->bool) -> io::Result<(u32,String)> {
        active(scope,&self.scope,current,cancelled)?;
        if page.len() < HEADER || page.len() > PAGE || &page[..4] != b"SPB1" { return Err(invalid("invalid native blob page")); }
        let index=u32_at(page,4);let count=u32_at(page,8);let size=u64_at(page,12);let len=u32_at(page,20) as usize;
        let hash=semio_framework_hash::hash(page);let encoded=hash.to_hex().to_string();
        if self.last==Some(index) && hash.as_bytes()==&self.previous { return Ok((index,encoded)); }
        let Some(expected)=self.next else { return Err(invalid("native blob publication complete")); };
        let offset=u64::from(index).checked_mul(PAYLOAD).ok_or_else(||invalid("invalid page offset"))?;
        if index != expected || count != self.count || size != self.size || offset > size || len as u64 != (size-offset).min(PAYLOAD) || page.len() != HEADER+len || page[24..HEADER] != self.previous { return Err(invalid("native blob page differs from its scope")); }
        store.put_blob_page(&encoded,page,&||cancelled() || !current(&self.scope)).await?;
        active(scope,&self.scope,current,cancelled)?;
        self.previous=*hash.as_bytes();self.next=index.checked_sub(1);self.last=Some(index);
        Ok((index,encoded))
    }
    pub async fn handle(&mut self,scope:&S,effect:Effect,store:&FolderEventLogStorage,current:&impl Fn(&S)->bool,cancelled:&impl Fn()->bool)->io::Result<Event>{
        let Effect::BlobWrite{req,media_type,bytes}=effect else{return Err(invalid("native page handler received a different effect"))};
        if !matches!((media_type.class,media_type.form),(MediaClass::Data,MediaForm::Value)){return Err(invalid("invalid native blob media type"))}
        let(index,hash)=self.put(scope,&bytes,store,current,cancelled).await?;
        Ok(Event::Completed{req,result:RequestOutcome::Ok(format!("{{\"index\":{index},\"hash\":\"{hash}\"}}").into_bytes())})
    }
}
