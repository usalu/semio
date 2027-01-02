const fs=require("fs"),assert=require("assert/strict");const p=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/",g=p+"🗑️generated/",sha=x=>Bun.SHA256.hash(x,"hex"),a=g+"bim-refresh-source-parent-stage/",b=g+"bim-pane-global-view-coherence-stage/";const ra=fs.readFileSync(a+"review.json"),rb=fs.readFileSync(b+"review.json");assert.equal(sha(ra),"4accf0690f8641930ce5562903fb52fa65149f5624db8045d662e61a6896f6a5");assert.equal(sha(rb),"91ca9684fbea6d1ba1336038a4dd73a9068ac78cf839787fc6ead4cb17cca992");const nr=JSON.parse(ra).changes[0],rr=JSON.parse(rb).changes.find(x=>x.path.endsWith("surfaces/🦀️.rs"));let n=fs.readFileSync(a+nr.after,"utf8"),r=fs.readFileSync(b+rr.after,"utf8");assert.equal(sha(n),nr.after);assert.equal(sha(r),rr.after);function sub(s,x,y){assert.equal(s.split(x).length,2,x);return s.replace(x,y)}
r=sub(r,"pub struct SurfaceContexts {\n    slots:","pub struct SurfaceContexts {\n    refresh_identity:u64,\n    slots:");
r=sub(r,"Self {slots: std::array::from_fn(|_| None),view_state: None,version:0,","Self {refresh_identity:0,slots: std::array::from_fn(|_| None),view_state: None,version:0,");
r=sub(r,"impl SurfaceContexts {\n    /// 🗑️ Sends",`#[cfg(target_has_atomic = "64")]
static NEXT_REFRESH_IDENTITY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

#[cfg(target_has_atomic = "64")]
fn next_refresh_identity() -> Option<u64> {
    use std::sync::atomic::Ordering;
    NEXT_REFRESH_IDENTITY.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1)).ok()
}

#[cfg(not(target_has_atomic = "64"))]
fn next_refresh_identity() -> Option<u64> { None }

impl SurfaceContexts {
    fn admit_refresh_identity(&mut self) -> Option<u64> {
        if self.refresh_identity == 0 { self.refresh_identity = next_refresh_identity()?; }
        Some(self.refresh_identity)
    }

    /// 🗑️ Sends`);
n=sub(n,"struct GlobalRefreshCompletion { registry:usize, version:u64,","struct GlobalRefreshCompletion { registry:u64, version:u64,");
n=sub(n,"proof.registry != registry as *const _ as usize || proof.version != registry.version","(registry.refresh_identity==0 || proof.registry != registry.refresh_identity) || proof.version != registry.version");
n=sub(n,"grant.copy_bytes=grant.copy_bytes.saturating_add(size_of::<GlobalRefreshCompletion>());","grant.copy_bytes=grant.copy_bytes.saturating_add(size_of::<GlobalRefreshCompletion>()+size_of::<u64>());");
n=sub(n,"let source=Arc::as_ptr(view.as_ref().ok_or_else(invalid)?) as usize;self.completion=Some(GlobalRefreshCompletion{registry:id,version:registry.version,source,installed:false,returned:false});","let source=Arc::as_ptr(view.as_ref().ok_or_else(invalid)?) as usize;if let Some(identity)=registry.admit_refresh_identity(){self.completion=Some(GlobalRefreshCompletion{registry:identity,version:registry.version,source,installed:false,returned:false});}");
n=sub(n,"proof.registry==registry as *const _ as usize && proof.version==registry.version","registry.refresh_identity!=0 && proof.registry==registry.refresh_identity && proof.version==registry.version");
const out=g+"bim-refresh-registry-identity-stage/";fs.mkdirSync(out,{recursive:true});let na=sha(n),rafter=sha(r);fs.writeFileSync(out+na,n);fs.writeFileSync(out+rafter,r);let result=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes:[{path:nr.path,before:nr.after,after:na,source:"object",stage:"host"},{path:rr.path,before:rr.after,after:rafter,source:"object",stage:"host"}],nativePin:"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01"},null,2)+"\n";fs.writeFileSync(out+"review.json",result);console.log(JSON.stringify({pin:sha(result),native:na,registry:rafter}));