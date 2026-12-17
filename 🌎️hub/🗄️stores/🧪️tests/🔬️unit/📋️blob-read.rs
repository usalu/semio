//! 🧪️ Neutral bounded blob cases cover both original backing owners.
use super::*;

fn decoded(text:&str)->Vec<u8>{text.as_bytes().chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect()}
fn scratch()->PathBuf{let root=std::env::temp_dir().join(format!("semio-blob-read-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));std::fs::create_dir_all(&root).unwrap();root}
async fn check(store:&mut HubBlobStore){
 let rows:Vec<serde_json::Value>=serde_json::from_str(include_str!("📋️blob.json")).unwrap();
 for row in rows {
  let length=row["length"].as_u64().unwrap()as usize;
  let bytes=if row["pattern"]=="hello"{b"hello".to_vec()}else{(0..length).map(|i|(i%251)as u8).collect()};
  let hash=ContentHash(decoded(row["blake3"].as_str().unwrap()).try_into().unwrap());
  store.put(hash,&bytes).await.unwrap();
  let mut source=store.open_bounded(&hash).await.unwrap().unwrap();
  assert_eq!(source.len(),length as u64);
  let mut scratch=[0u8;37];
  assert!(source.read_range(0,&mut scratch).await.is_err());
  assert_eq!(source.verified_original().is_some(),row["verifiedBefore"].as_bool().unwrap());
  if length > 0 { assert!(source.verify_next(&mut []).await.is_err()); }
  let mut turns=0;loop{turns+=1;match source.verify_next(&mut scratch).await.unwrap(){BlobVerification::Pending{scanned,total}=>{assert!(scanned<=total);assert!(turns<=length/37+2);assert!(source.verified_original().is_none())},BlobVerification::Verified=>break}}
  assert_eq!(source.verified_original().is_some(),row["verifiedAfter"].as_bool().unwrap());
  { let verified=source.verified_original().unwrap();assert_eq!(verified.address(),hash);assert_eq!(verified.len(),length as u64); }
  for range in row["ranges"].as_array().unwrap(){let offset=range[0].as_u64().unwrap()as usize;let requested=range[1].as_u64().unwrap()as usize;let mut output=vec![0xa5;requested];let count=source.read_range(offset as u64,&mut output).await.unwrap();let expected=requested.min(length-offset).min(HUB_BLOB_READ_CHUNK);assert_eq!(count,expected);assert_eq!(&output[..count],&bytes[offset..offset+count]);assert!(output[count..].iter().all(|b|*b==0xa5));}
  assert!(source.read_range(length as u64+1,&mut scratch).await.is_err());
  source.close();
 }
}

#[tokio::test]
async fn bounded_verified_ranges_use_memory_and_durable_sources(){
 let mut memory=HubBlobStore::ephemeral();let wrong=server::storage::content_hash(b"other");assert!(memory.put(wrong,b"hello").await.is_err());assert!(!memory.has(&wrong).await);check(&mut memory).await;
 let root=scratch();let mut durable=HubBlobStore::open(&root).await.unwrap();check(&mut durable).await;
 drop(durable);std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn held_file_survives_path_replacement_and_new_source_rejects_bad_hash(){
 let root=scratch();let mut store=HubBlobStore::open(&root).await.unwrap();let hash=server::storage::content_hash(b"hello");store.put(hash,b"hello").await.unwrap();
 let mut held=store.open_bounded(&hash).await.unwrap().unwrap();let mut scratch=[0;8];assert_eq!(held.verify_next(&mut scratch).await.unwrap(),BlobVerification::Verified);
 let path=store.path(&hash).unwrap();tokio::fs::rename(&path,root.join("prior")).await.unwrap();tokio::fs::write(&path,b"world").await.unwrap();
 {let mut verified=held.verified_original().unwrap();assert_eq!(verified.address(),hash);assert_eq!(verified.read_range(0,&mut scratch).await.unwrap(),5);}assert_eq!(&scratch[..5],b"hello");held.close();
 let mut replacement=store.open_bounded(&hash).await.unwrap().unwrap();assert!(replacement.verify_next(&mut scratch).await.is_err());assert!(replacement.verified_original().is_none());assert!(replacement.read_range(0,&mut scratch).await.is_err());replacement.close();
 drop(store);std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn concurrent_cas_put_never_overwrites_a_published_source(){
 let root=scratch();let mut first=HubBlobStore::open(&root).await.unwrap();let mut second=HubBlobStore::open(&root).await.unwrap();let hash=server::storage::content_hash(b"hello");
 let(a,b)=tokio::join!(first.put(hash,b"hello"),second.put(hash,b"hello"));a.unwrap();b.unwrap();
 let mut held=first.open_bounded(&hash).await.unwrap().unwrap();let mut scratch=[0;8];assert_eq!(held.verify_next(&mut scratch).await.unwrap(),BlobVerification::Verified);
 assert!(matches!(second.put(hash,b"world").await,Err(StorageError::Conflict(_))));assert_eq!(held.read_range(0,&mut scratch).await.unwrap(),5);assert_eq!(&scratch[..5],b"hello");held.close();
 drop(first);drop(second);std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn prepared_blob_source_outlives_the_store_lock_and_owner() {
    let bytes = b"hello";
    let hash = server::storage::content_hash(bytes);
    let mut store = HubBlobStore::ephemeral();
    store.put(hash, bytes).await.unwrap();
    let original = Arc::clone(store.memory.get(&hash).unwrap());
    let store = tokio::sync::Mutex::new(store);
    let source = store.lock().await.bounded_source(&hash).unwrap();
    {
        let mut store = store.try_lock().expect("preparing a source returns the parent lock");
        store.put(server::storage::content_hash(b"other"), b"other").await.unwrap();
    }
    drop(store);
    let mut opened = source.open().await.unwrap().unwrap();
    let BlobBacking::Memory(retained) = &opened.backing else { panic!("ephemeral source") };
    assert!(Arc::ptr_eq(&original, retained));
    let mut output = [0; 8];
    assert_eq!(opened.verify_next(&mut output).await.unwrap(), BlobVerification::Verified);
    assert_eq!(opened.read_range(0, &mut output).await.unwrap(), bytes.len());
    assert_eq!(&output[..bytes.len()], bytes);
}

#[tokio::test]
async fn durable_address_can_open_after_the_store_is_retired() {
    let root = scratch();
    let mut store = HubBlobStore::open(&root).await.unwrap();
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("📋️blob.json")).unwrap();
    let row = rows.iter().find(|row| row["name"] == "multipage").unwrap();
    let length = row["length"].as_u64().unwrap() as usize;
    let payload: Vec<u8> = (0..length).map(|index| (index % 251) as u8).collect();
    let hash = ContentHash(decoded(row["blake3"].as_str().unwrap()).try_into().unwrap());
    store.put(hash, &payload).await.unwrap();
    store.put(hash, &payload).await.unwrap();
    let mut conflicting = payload.clone();
    *conflicting.last_mut().unwrap() ^= 1;
    assert!(matches!(store.put(hash, &conflicting).await, Err(StorageError::Conflict(_))));
    let source = store.bounded_source(&hash).unwrap();
    let missing = store.bounded_source(&server::storage::content_hash(b"missing")).unwrap();
    drop(store);
    assert!(missing.open().await.unwrap().is_none());
    let mut opened = source.open().await.unwrap().unwrap();
    let mut output = [0; HUB_BLOB_READ_CHUNK];
    assert_eq!(
        opened.verify_next(&mut output).await.unwrap(),
        BlobVerification::Pending { scanned: HUB_BLOB_READ_CHUNK as u64, total: payload.len() as u64 }
    );
    assert_eq!(opened.verify_next(&mut output).await.unwrap(), BlobVerification::Verified);
    let tail = &payload[HUB_BLOB_READ_CHUNK..];
    assert_eq!(opened.read_range(HUB_BLOB_READ_CHUNK as u64, &mut output).await.unwrap(), tail.len());
    assert_eq!(&output[..tail.len()], tail);
    opened.close();
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn staged_durable_source_verifies_before_publication_and_aborts(){
 let rows:Vec<serde_json::Value>=serde_json::from_str(include_str!("📋️blob.json")).unwrap();let root=scratch();let store=HubBlobStore::open(&root).await.unwrap();
 for row in rows{
  let length=row["length"].as_u64().unwrap() as usize;let bytes=if row["pattern"]=="hello"{b"hello".to_vec()}else{(0..length).map(|i|(i%251)as u8).collect()};let hash=ContentHash(decoded(row["blake3"].as_str().unwrap()).try_into().unwrap());
  let mut canceled=store.begin_bounded_write(hash,length as u64).await.unwrap();assert!(canceled.append(1,b"x").await.is_err());if !bytes.is_empty(){canceled.append(0,&bytes[..bytes.len().min(HUB_BLOB_READ_CHUNK)]).await.unwrap();}canceled.abort().await.unwrap();assert!(!tokio::fs::try_exists(store.path(&hash).unwrap()).await.unwrap());
  let mut short=store.begin_bounded_write(hash,length as u64+1).await.unwrap();for (index,chunk) in bytes.chunks(HUB_BLOB_READ_CHUNK).enumerate(){short.append((index*HUB_BLOB_READ_CHUNK)as u64,chunk).await.unwrap();}assert!(short.commit().await.is_err());assert!(!tokio::fs::try_exists(store.path(&hash).unwrap()).await.unwrap());
  if !bytes.is_empty(){let mut changed=bytes.clone();changed[0]^=1;let mut wrong=store.begin_bounded_write(hash,length as u64).await.unwrap();for(index,chunk)in changed.chunks(HUB_BLOB_READ_CHUNK).enumerate(){wrong.append((index*HUB_BLOB_READ_CHUNK)as u64,chunk).await.unwrap();}assert!(wrong.commit().await.is_err());assert!(!tokio::fs::try_exists(store.path(&hash).unwrap()).await.unwrap());}
  let mut staged=store.begin_bounded_write(hash,length as u64).await.unwrap();for (index,chunk) in bytes.chunks(HUB_BLOB_READ_CHUNK).enumerate(){staged.append((index*HUB_BLOB_READ_CHUNK)as u64,chunk).await.unwrap();}let receipt=staged.commit().await.unwrap();assert_eq!(receipt.hash(),hash);assert_eq!(receipt.len(),length as u64);
  let mut read=store.open_bounded(&hash).await.unwrap().unwrap();let mut scratch=[0;HUB_BLOB_READ_CHUNK];while read.verify_next(&mut scratch).await.unwrap()!=BlobVerification::Verified{};let mut recovered=Vec::new();while recovered.len()<length{let offset=recovered.len();let count=read.read_range(offset as u64,&mut scratch).await.unwrap();recovered.extend_from_slice(&scratch[..count]);}assert_eq!(recovered,bytes);read.close();
 }
 drop(store);std::fs::remove_dir_all(root).unwrap();
}

struct FixtureBlobInput<'a>{bytes:&'a [u8],offset:usize}
impl HubBlobInput for FixtureBlobInput<'_>{
 async fn read(&mut self,output:&mut [u8])->Result<usize,StorageError>{let count=output.len().min(self.bytes.len()-self.offset).min(37);output[..count].copy_from_slice(&self.bytes[self.offset..self.offset+count]);self.offset+=count;Ok(count)}
}

#[tokio::test]
async fn bounded_input_publishes_only_verified_complete_uncanceled_sources(){
 let rows:Vec<serde_json::Value>=serde_json::from_str(include_str!("📋️blob.json")).unwrap();let root=scratch();let store=HubBlobStore::open(&root).await.unwrap();
 for row in rows{
  let length=row["length"].as_u64().unwrap() as usize;let bytes=if row["pattern"]=="hello"{b"hello".to_vec()}else{(0..length).map(|i|(i%251)as u8).collect()};let hash=ContentHash(decoded(row["blake3"].as_str().unwrap()).try_into().unwrap());
  let mut input=FixtureBlobInput{bytes:&bytes,offset:0};let mut progress=Vec::new();let receipt=store.ingest_bounded(hash,length as u64,&mut input,|done,_|{progress.push(done);true}).await.unwrap();assert_eq!(receipt.hash(),hash);assert_eq!(receipt.len(),length as u64);assert_eq!(input.offset,length);assert!(progress.windows(2).all(|w|w[0]<=w[1]));
  let mut read=store.open_bounded(&hash).await.unwrap().unwrap();let mut page=[0;HUB_BLOB_READ_CHUNK];while read.verify_next(&mut page).await.unwrap()!=BlobVerification::Verified{};let mut recovered=Vec::new();while recovered.len()<length{let n=read.read_range(recovered.len() as u64,&mut page).await.unwrap();recovered.extend_from_slice(&page[..n]);}assert_eq!(recovered,bytes);
 }
 let missing=server::storage::content_hash(b"missing");let mut short=FixtureBlobInput{bytes:b"miss",offset:0};assert!(store.ingest_bounded(missing,7,&mut short,|_,_|true).await.is_err());assert!(!tokio::fs::try_exists(store.path(&missing).unwrap()).await.unwrap());
 let mut extra=FixtureBlobInput{bytes:b"missing!",offset:0};assert!(store.ingest_bounded(missing,7,&mut extra,|_,_|true).await.is_err());assert!(!tokio::fs::try_exists(store.path(&missing).unwrap()).await.unwrap());
 let mut changed=FixtureBlobInput{bytes:b"changed",offset:0};assert!(store.ingest_bounded(missing,7,&mut changed,|_,_|true).await.is_err());assert!(!tokio::fs::try_exists(store.path(&missing).unwrap()).await.unwrap());
 let mut canceled=FixtureBlobInput{bytes:b"missing",offset:0};assert!(store.ingest_bounded(missing,7,&mut canceled,|_,_|false).await.is_err());assert!(!tokio::fs::try_exists(store.path(&missing).unwrap()).await.unwrap());
 let mut interrupted=FixtureBlobInput{bytes:b"missing",offset:0};assert!(store.ingest_bounded(missing,7,&mut interrupted,|done,_|done==0).await.is_err());assert_eq!(interrupted.offset,7);assert!(!tokio::fs::try_exists(store.path(&missing).unwrap()).await.unwrap());
 assert!(std::fs::read_dir(&root).unwrap().all(|entry|!entry.unwrap().file_name().to_string_lossy().starts_with(".incoming-")));drop(store);std::fs::remove_dir_all(root).unwrap();
}

struct FixturePackageAuthority(tokio::sync::RwLock<super::package_read::PackageReadBinding>);
impl super::package_read::PackageReadAuthority for FixturePackageAuthority {
 type Guard<'a> = tokio::sync::RwLockReadGuard<'a, super::package_read::PackageReadBinding>;
 async fn admit<'a>(&'a self, binding: &super::package_read::PackageReadBinding) -> Result<Self::Guard<'a>, StorageError> {
  let guard = self.0.read().await;
  if *guard != *binding { return Err(StorageError::Conflict("admission changed".into())); }
  Ok(guard)
 }
}

#[tokio::test]
async fn package_lease_holds_verified_source_and_rejects_spoofing_and_revocation() {
 use super::package_read::{PackageReadBinding, PackageReadLease};
 let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("📋️blob.json")).unwrap();
 let row = rows.iter().find(|row| row["name"] == "hello").unwrap();
 let hash = ContentHash(decoded(row["blake3"].as_str().unwrap()).try_into().unwrap());
 let binding = PackageReadBinding { actor:"actor".into(), session:"session".into(), document:"document".into(), link:"link".into(), revision:"revision".into(), operation:"operation".into(), store_generation:1, work_generation:2, hash };
 let authority = FixturePackageAuthority(tokio::sync::RwLock::new(binding.clone()));
 let root=scratch(); let mut store=HubBlobStore::open(&root).await.unwrap(); store.put(hash,b"hello").await.unwrap();
 let mut canceled=PackageReadLease::open(&store,&authority,binding.clone()).await.unwrap();
 canceled.close(&binding).unwrap();canceled.close(&binding).unwrap();
 let mut page=[0;8];assert!(canceled.verify(&binding,&mut page).await.is_err());drop(canceled);
 let mut lease=PackageReadLease::open(&store,&authority,binding.clone()).await.unwrap();
 assert!(lease.read(&binding,0,&mut page).await.is_err());
 let mut variants=Vec::new();
 let mut v=binding.clone();v.actor="other".into();variants.push(v);
 let mut v=binding.clone();v.document="other".into();variants.push(v);
 let mut v=binding.clone();v.link="other".into();variants.push(v);
 let mut v=binding.clone();v.revision="other".into();variants.push(v);
 let mut v=binding.clone();v.operation="other".into();variants.push(v);
 let mut v=binding.clone();v.session="other".into();variants.push(v);
 let mut v=binding.clone();v.store_generation+=1;variants.push(v);
 let mut v=binding.clone();v.work_generation+=1;variants.push(v);
 let mut v=binding.clone();v.hash=server::storage::content_hash(b"other");variants.push(v);
 for v in variants { assert!(lease.close(&v).is_err()); assert!(lease.verify(&v,&mut page).await.is_err()); }
 assert_eq!(lease.verify(&binding,&mut page).await.unwrap(),BlobVerification::Verified);
 let path=store.path(&hash).unwrap();tokio::fs::rename(&path,root.join("prior")).await.unwrap();tokio::fs::write(&path,b"world").await.unwrap();
 assert_eq!(lease.read(&binding,0,&mut page).await.unwrap(),5);assert_eq!(&page[..5],b"hello");
 authority.0.write().await.store_generation+=1;
 assert!(lease.read(&binding,0,&mut page).await.is_err());
 *authority.0.write().await=binding.clone();
 assert!(lease.read(&binding,0,&mut page).await.is_err());
 lease.close(&binding).unwrap();lease.close(&binding).unwrap();drop(lease);drop(store);std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn package_session_obeys_neutral_pages_and_retires() {
 use super::package_read::{PackageReadBinding, PackageReadSession};
 let vector:serde_json::Value=serde_json::from_str(include_str!("📋️package-session.json")).unwrap();
 let bytes=vector["payload"].as_str().unwrap().as_bytes();
 let hash=server::storage::content_hash(bytes);
 let binding=PackageReadBinding{actor:"actor".into(),session:"session".into(),document:"document".into(),link:"link".into(),revision:"revision".into(),operation:"operation".into(),store_generation:1,work_generation:2,hash};
 let authority=FixturePackageAuthority(tokio::sync::RwLock::new(binding.clone()));
 let mut store=HubBlobStore::ephemeral();store.put(hash,bytes).await.unwrap();
 let max=vector["maxPage"].as_u64().unwrap() as usize;
 let mut session=PackageReadSession::open(&store,&authority,binding.clone(),max).await.unwrap();
 let mut page=vec![0;max];
 for name in vector["rejectedBindings"].as_array().unwrap() {
  let mut changed=binding.clone();
  match name.as_str().unwrap(){"actor"=>changed.actor.push('x'),"session"=>changed.session.push('x'),"document"=>changed.document.push('x'),"link"=>changed.link.push('x'),"revision"=>changed.revision.push('x'),"operation"=>changed.operation.push('x'),"storeGeneration"=>changed.store_generation+=1,"workGeneration"=>changed.work_generation+=1,"hash"=>changed.hash=server::storage::content_hash(b"other"),_=>panic!("unknown binding")}
  assert!(session.verify(&changed,&mut page).await.is_err());assert!(session.cancel(&changed).is_err());
 }
 assert!(session.verify(&binding,&mut vec![0;max+1]).await.is_err());
 while session.verify(&binding,&mut page).await.unwrap()!=BlobVerification::Verified {}
 for read in vector["reads"].as_array().unwrap(){let n=session.read(&binding,read["offset"].as_u64().unwrap(),&mut page[..read["length"].as_u64().unwrap() as usize]).await.unwrap();assert_eq!(&page[..n],read["text"].as_str().unwrap().as_bytes());}
 session.cancel(&binding).unwrap();session.close(&binding).unwrap();assert!(session.read(&binding,0,&mut page).await.is_err());
 let mut revoked=PackageReadSession::open(&store,&authority,binding.clone(),max).await.unwrap();
 authority.0.write().await.work_generation+=1;assert!(revoked.verify(&binding,&mut page).await.is_err());
 *authority.0.write().await=binding.clone();assert!(revoked.verify(&binding,&mut page).await.is_err());
}
