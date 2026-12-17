//! 📥️ A single bounded capture tied to an authenticated document socket.
use super::*;
use protocol::original::{ErrorCode, Frontier, UploadClient, UploadServer};
use semio_hub_ledgers::pair_blobs::BlobUpload;

struct Capture { request_id:u64, expected:os_directory::ArtifactFrontier, length:u64, upload:BlobUpload, touched:tokio::time::Instant }
#[derive(Default)]
pub(super) struct OriginalUpload { capture:Option<Capture> }
fn expected(frontier:Frontier)->os_directory::ArtifactFrontier { os_directory::ArtifactFrontier {document_id:frontier.document_id,head_edit_ordinal:frontier.head_edit_ordinal,head_edit_id:frontier.head_edit_id,last_commit_seq:frontier.last_commit_seq,chain_hash:os_directory::ArtifactHash(frontier.chain_hash)} }
fn error(request_id:u64,code:ErrorCode)->UploadServer {UploadServer::Error{request_id,code}}
fn page_end(cursor:u64,total:u64,offset:u64,length:usize)->Option<u64> {
    let end=offset.checked_add(u64::try_from(length).ok()?)?;
    (offset==cursor && (1..=protocol::original::PAGE_BYTES).contains(&length) && end<=total).then_some(end)
}
fn deadline()->tokio::time::Instant {tokio::time::Instant::now()+std::time::Duration::from_secs(2)}
impl OriginalUpload {
    pub(super) fn frontier_for(&self, message:&UploadClient)->Option<os_directory::ArtifactFrontier> {
        match message {
            UploadClient::Open{frontier,..}=>Some(expected(frontier.clone())),
            UploadClient::Page{request_id,..}|UploadClient::Commit{request_id}|UploadClient::Cancel{request_id}=>self.capture.as_ref().filter(|c|c.request_id==*request_id).map(|c|c.expected.clone()),
        }
    }
    /// 🧹️ Retires a capture without retaining the document write gate.
    pub(super) async fn close(&mut self) {if let Some(mut capture)=self.capture.take(){let _=capture.upload.close().await;}}
    /// ⏱️ Retires a stalled capture after the bounded socket idle interval.
    pub(super) async fn expire(&mut self) {if self.capture.as_ref().is_some_and(|c|c.touched.elapsed()>std::time::Duration::from_secs(30)){self.close().await;}}
    /// 📥️ Handles one upload message using only the socket's current session and exact frontier.
    pub(super) async fn handle(&mut self,state:&HubState,live:&SocketLiveLeaseV1,handle:&db::ArtifactHandle,message:UploadClient)->UploadServer {
        let request_id=match &message {UploadClient::Open{request_id,..}|UploadClient::Page{request_id,..}|UploadClient::Commit{request_id}|UploadClient::Cancel{request_id}=>*request_id};
        if matches!(&message,UploadClient::Open{..}) {
            if self.capture.is_some(){return error(request_id,ErrorCode::InvalidRequest)}
            let UploadClient::Open{frontier,length,..}=message else {unreachable!()};
            let expected=expected(frontier);
            let Some(guard)=member_query::MemberQueryFrontierGuard::acquire_capture(state,live,handle,&expected,deadline()).await else {return error(request_id,ErrorCode::StaleFrontier)};
            let upload=match BlobUpload::new(Some(length)){Ok(upload)=>upload,Err(_)=>return error(request_id,ErrorCode::Unavailable)};
            drop(guard);
            self.capture=Some(Capture{request_id,expected,length,upload,touched:tokio::time::Instant::now()});
            return UploadServer::Opened{request_id};
        }
        if !self.capture.as_ref().is_some_and(|c|c.request_id==request_id){return error(request_id,ErrorCode::InvalidRequest)}
        if matches!(&message,UploadClient::Cancel{..}){self.close().await;return UploadServer::Closed{request_id}}
        let capture=self.capture.as_mut().expect("capture checked");
        let Some(guard)=member_query::MemberQueryFrontierGuard::acquire_capture(state,live,handle,&capture.expected,deadline()).await else {self.close().await;return error(request_id,ErrorCode::StaleFrontier)};
        match message {
            UploadClient::Page{offset,bytes,..}=>{
                if page_end(capture.upload.written() as u64,capture.length,offset,bytes.len()).is_none() {
                    drop(guard);self.close().await;return error(request_id,ErrorCode::InvalidRequest)
                }
                let result=capture.upload.append_page(offset,&bytes);
                let next_offset=capture.upload.written() as u64;
                drop(guard);
                if result.is_err(){self.close().await;return error(request_id,ErrorCode::InvalidRequest)}
                capture.touched=tokio::time::Instant::now();
                UploadServer::Accepted{request_id,next_offset}
            }
            UploadClient::Commit{..}=>{
                if capture.upload.written() as u64!=capture.length {drop(guard);self.close().await;return error(request_id,ErrorCode::InvalidRequest)}
                let capture=self.capture.take().expect("capture checked");
                let (address,pages)=match capture.upload.seal(None).await {Ok(value)=>value,Err(_)=>return error(request_id,ErrorCode::Corrupt)};
                if !guard.is_current(deadline()).await {return error(request_id,ErrorCode::StaleFrontier)}
                let committed=match state.db.storage().await.payload().await.put(pages).await {Ok(value)=>value,Err(_)=>return error(request_id,ErrorCode::Unavailable)};
                if committed!=address || !guard.is_current(deadline()).await {return error(request_id,ErrorCode::Corrupt)}
                drop(guard);
                UploadServer::Committed{request_id,length:capture.length,hash:address.0}
            }
            _=>unreachable!(),
        }
    }
    /// 🔐️ Revalidates capture authority before handing its reply to the socket.
    pub(super) async fn reply_current(&self,state:&HubState,live:&SocketLiveLeaseV1,handle:&db::ArtifactHandle,frontier:&os_directory::ArtifactFrontier)->bool {
        member_query::MemberQueryFrontierGuard::acquire_capture(state,live,handle,frontier,deadline()).await.is_some()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn original_capture_obeys_page_contract() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🔣️capture.json")).unwrap();
        for row in fixture["pages"].as_array().unwrap() {
            assert_eq!(super::page_end(row[0].as_u64().unwrap(),row[1].as_u64().unwrap(),row[2].as_u64().unwrap(),row[3].as_u64().unwrap() as usize),row[4].as_u64());
        }
    }
}
