//! 📦️ Verified retained payload pages for an authenticated original query.
use super::*;
use db::storage::PayloadStorage as _;
use semio_hub_artifact_authority::{AuthorityError, OperationContext};

/// 🔐️ Retains the exact pages hashed under the query's content address.
pub(super) struct VerifiedOriginalPayload {
    pages: db::storage::DbIoPages,
}
impl VerifiedOriginalPayload {
    /// 📥️ Reads the storage-owned pages and verifies every byte before lending any range.
    pub(super) async fn open(state:&HubState,hash:db::ContentHash,context:&OperationContext<'_>,mut progress:impl FnMut(u64,u64))->Result<Self,AuthorityError>{
        context.checkpoint()?;
        let pages=state.db.storage().await.payload().await.get(&hash).await.map_err(|error|AuthorityError::Store(error.to_string()))?;
        let total=pages.len();let mut scanned=0usize;let mut hasher=semio_framework_hash::Hasher::new();
        for index in 0..pages.page_count(){
            context.checkpoint()?;
            let page=pages.page(index).ok_or(AuthorityError::BlobIntegrity("original payload page"))?;
            scanned=scanned.checked_add(page.len()).ok_or(AuthorityError::ResourceLimit("original payload length"))?;
            hasher.update(page);progress(scanned as u64,total as u64);semio_framework_async::yield_once().await;
        }
        if scanned!=total||hasher.finalize().as_bytes()!=&hash.0{return Err(AuthorityError::BlobIntegrity("original payload address"))}
        context.checkpoint()?;Ok(Self{pages})
    }
    /// 📏️ Reports the length of the verified retained bytes.
    pub(super) fn length(&self)->u64{self.pages.len() as u64}
    /// 📄️ Copies one bounded requested range from those same verified pages.
    pub(super) fn read(&self,offset:u64,length:u32)->Option<Vec<u8>>{
        copy_range((0..self.pages.page_count()).filter_map(|index|self.pages.page(index)),self.pages.len(),offset,length)
    }
    /// ♻️ Returns the retained page leases through their original storage owner.
    pub(super) async fn close(mut self)->Result<(),db::DbError>{
        while !self.pages.terminal_is_empty(){self.pages.close_step()?;semio_framework_async::yield_once().await}Ok(())
    }
}

fn copy_range<'a>(pages:impl Iterator<Item=&'a[u8]>,total:usize,offset:u64,length:u32)->Option<Vec<u8>>{
    let start=usize::try_from(offset).ok()?;let length=usize::try_from(length).ok()?;
    if length==0||length>protocol::original::PAGE_BYTES||start.checked_add(length)?>total{return None}
    let mut output=Vec::with_capacity(length);let mut cursor=0usize;let end=start+length;
    for page in pages{let next=cursor.checked_add(page.len())?;let from=start.max(cursor);let to=end.min(next);if from<to{output.extend_from_slice(&page[from-cursor..to-cursor])}cursor=next;if cursor>=end{break}}
    (output.len()==length).then_some(output)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn retained_page_ranges_match_shared_fixture(){
        let fixture:serde_json::Value=serde_json::from_str(include_str!("verified-payload.json")).unwrap();
        let pages:Vec<&[u8]>=fixture["pages"].as_array().unwrap().iter().map(|page|page.as_str().unwrap().as_bytes()).collect();
        let total=pages.iter().map(|page|page.len()).sum();
        for row in fixture["cases"].as_array().unwrap(){
            let actual=copy_range(pages.iter().copied(),total,row["offset"].as_u64().unwrap(),row["length"].as_u64().unwrap() as u32);
            assert_eq!(actual.as_deref(),row["expected"].as_str().map(str::as_bytes));
        }
    }
}
