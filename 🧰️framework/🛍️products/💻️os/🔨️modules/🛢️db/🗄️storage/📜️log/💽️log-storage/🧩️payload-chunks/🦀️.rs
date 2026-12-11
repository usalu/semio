//! 🧩️ Canonical LOG payload manifest and staged chunk identities.
use super::ContentHash;

const MAGIC:[u8;4]=*b"SLP1";
const MANIFEST_BYTES:usize=52;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct PayloadManifest{pub stage:u64,pub length:u64,pub hash:ContentHash}
impl PayloadManifest{
 pub fn encode(self)->[u8;MANIFEST_BYTES]{
  let mut out=[0;MANIFEST_BYTES];out[..4].copy_from_slice(&MAGIC);out[4..12].copy_from_slice(&self.stage.to_be_bytes());out[12..20].copy_from_slice(&self.length.to_be_bytes());out[20..].copy_from_slice(&self.hash.0);out
 }
 pub fn chunk_length(self,index:u64)->Option<usize>{
  let offset=index.checked_mul(super::DB_IO_PAGE_BYTES as u64)?;
  if offset>=self.length{return None}
  Some((self.length-offset).min(super::DB_IO_PAGE_BYTES as u64) as usize)
 }
 pub fn decode_for(hash:ContentHash,bytes:&[u8])->Option<Self>{Self::decode(bytes).filter(|manifest|manifest.hash==hash)}
 pub fn decode(bytes:&[u8])->Option<Self>{
  if bytes.len()!=MANIFEST_BYTES||bytes[..4]!=MAGIC{return None}
  let stage=u64::from_be_bytes(bytes[4..12].try_into().ok()?);if stage==0{return None}
  Some(Self{stage,length:u64::from_be_bytes(bytes[12..20].try_into().ok()?),hash:ContentHash(bytes[20..52].try_into().ok()?)})
 }
}

pub(super) fn chunk_key(stage:u64,index:u64)->Option<[u8;16]>{
 if stage==0{return None}let mut key=[0;16];key[..8].copy_from_slice(&stage.to_be_bytes());key[8..].copy_from_slice(&index.to_be_bytes());Some(key)
}

#[cfg(test)]
mod tests{
 use super::*;
 fn hex(value:&str)->Vec<u8>{(0..value.len()).step_by(2).map(|i|u8::from_str_radix(&value[i..i+2],16).unwrap()).collect()}
 #[test]
 fn manifest_and_chunk_key_match_neutral_law(){
  let f:serde_json::Value=serde_json::from_str(include_str!("🧫️fixture.json")).unwrap();
  let manifest=PayloadManifest{stage:f["stage"].as_u64().unwrap(),length:f["length"].as_u64().unwrap(),hash:ContentHash(hex(f["hashHex"].as_str().unwrap()).try_into().unwrap())};
  let bytes=hex(f["manifestHex"].as_str().unwrap());assert_eq!(manifest.encode().as_slice(),bytes);assert_eq!(PayloadManifest::decode(&bytes),Some(manifest));assert_eq!(PayloadManifest::decode_for(manifest.hash,&bytes),Some(manifest));assert!(PayloadManifest::decode_for(ContentHash([255;32]),&bytes).is_none());
  assert_eq!(manifest.chunk_length(f["chunkIndex"].as_u64().unwrap()),Some(f["chunkLength"].as_u64().unwrap() as usize));assert!(manifest.chunk_length(u64::MAX).is_none());
  assert_eq!(chunk_key(manifest.stage,f["chunkIndex"].as_u64().unwrap()).unwrap().as_slice(),hex(f["chunkKeyHex"].as_str().unwrap()));
  assert!(PayloadManifest::decode(&bytes[..bytes.len()-1]).is_none());let mut trailing=bytes.clone();trailing.push(0);assert!(PayloadManifest::decode(&trailing).is_none());
  let mut invalid=bytes.clone();invalid[4..12].fill(0);assert!(PayloadManifest::decode(&invalid).is_none());assert!(chunk_key(0,0).is_none());
 }
}
