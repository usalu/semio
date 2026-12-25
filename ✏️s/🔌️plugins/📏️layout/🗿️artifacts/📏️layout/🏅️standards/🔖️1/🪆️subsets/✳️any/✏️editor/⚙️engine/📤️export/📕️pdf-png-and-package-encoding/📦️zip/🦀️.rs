//! 📦️ The three package members retain inline metadata and write bounded stored ZIP records under original output grants.
use crate::output::{ChunkRope,OutputWork};
use std::mem::{MaybeUninit,size_of};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum PackageMember{Document,Preflight,Manifest}
impl PackageMember{pub fn name(self)->&'static str{match self{Self::Document=>"document.json",Self::Preflight=>"preflight-report.json",Self::Manifest=>"package-manifest.json"}}fn ordinal(self)->usize{self as usize}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct ZipEntry{pub member:PackageMember,pub crc:u32,pub size:u32,pub offset:u32}
#[derive(Clone,Debug,Default,PartialEq,Eq)]pub struct ZipState{pub entries:[Option<ZipEntry>;3],pub count:usize,pub current:Option<PackageMember>,pub current_crc:u32,pub current_size:u32,pub current_offset:u32}
impl ZipState{pub fn entry(&self,index:usize)->Option<ZipEntry>{self.entries.get(index).copied().flatten()}pub fn pop(&mut self)->Option<ZipEntry>{if self.count==0{return None}self.count-=1;self.entries[self.count].take()}pub fn terminal_is_empty(&self)->bool{self.count==0&&self.current.is_none()&&self.entries.iter().all(Option::is_none)}}
struct Fragment{bytes:[MaybeUninit<u8>;128],len:usize}
impl Fragment{
 fn new()->Self{Self{bytes:[MaybeUninit::uninit();128],len:0}}
 fn bytes(&self)->&[u8]{unsafe{std::slice::from_raw_parts(self.bytes.as_ptr().cast::<u8>(),self.len)}}
 fn append(&mut self,bytes:&[u8]){assert!(self.len+bytes.len()<=128);for byte in bytes{self.bytes[self.len].write(*byte);self.len+=1}}
 fn u16(&mut self,value:u16){self.append(&value.to_le_bytes())}fn u32(&mut self,value:u32){self.append(&value.to_le_bytes())}
 fn local(member:PackageMember)->Self{Self::local_named(member.name().as_bytes())}
 fn local_named(name:&[u8])->Self{let mut f=Self::new();f.u32(0x04034b50);f.u16(20);f.u16(8);f.u16(0);f.u16(0);f.u16(33);f.u32(0);f.u32(0);f.u32(0);f.u16(name.len()as u16);f.u16(0);f.append(name);f}
 fn descriptor(entry:ZipEntry)->Self{let mut f=Self::new();f.u32(0x08074b50);f.u32(entry.crc);f.u32(entry.size);f.u32(entry.size);f}
 fn central(entry:ZipEntry)->Self{Self::central_named(entry.member.name().as_bytes(),entry.crc,entry.size,entry.offset)}
 fn central_named(name:&[u8],crc:u32,size:u32,offset:u32)->Self{let mut f=Self::new();f.u32(0x02014b50);f.u16(20);f.u16(20);f.u16(8);f.u16(0);f.u16(0);f.u16(33);f.u32(crc);f.u32(size);f.u32(size);f.u16(name.len()as u16);f.u16(0);f.u16(0);f.u16(0);f.u16(0);f.u32(0);f.u32(offset);f.append(name);f}
 fn end(count:u16,size:u32,offset:u32)->Self{let mut f=Self::new();f.u32(0x06054b50);f.u16(0);f.u16(0);f.u16(count);f.u16(count);f.u32(size);f.u32(offset);f.u16(0);f}
}
const METADATA:usize=size_of::<ZipState>()*2+size_of::<Fragment>()*2;
fn admit(output:&ChunkRope,length:usize,inspection:usize,work:&mut OutputWork)->Result<bool,String>{if output.len.checked_add(length).is_none_or(|n|n>crate::MAX_LAYOUT_EXPORT_OUTPUT_BYTES){return Err("layout-export-output-limit".into())}if !output.has_room(length){return Ok(false)}let depth=output.write_depth().map_err(|_|"layout-output-path-demand")?;let g=work.remaining();let copy=METADATA+inspection+length+size_of::<usize>()*3;if g.maximum_items<2||g.maximum_copy_bytes<copy||g.maximum_depth<depth.max(1){return Ok(false)}work.copy(METADATA+inspection,1)?;Ok(true)}
pub fn begin(state:&mut ZipState,output:&mut ChunkRope,member:PackageMember,work:&mut OutputWork)->Result<bool,String>{if state.current.is_some()||state.count>=3||state.count!=member.ordinal(){return Err("layout-export-package-entry-state".into())}let offset=u32::try_from(output.len).map_err(|_|"layout-export-output-limit")?;if !admit(output,30+member.name().len(),0,work)?{return Ok(false)}let header=Fragment::local(member);output.append(header.bytes(),work)?;state.current=Some(member);state.current_offset=offset;state.current_crc=0;state.current_size=0;Ok(true)}
pub fn data(state:&mut ZipState,output:&mut ChunkRope,bytes:&[u8],work:&mut OutputWork)->Result<bool,String>{if state.current.is_none(){return Err("layout-export-package-no-entry".into())}if bytes.len()>crate::OUTPUT_CHUNK_BYTES{return Err("layout-export-package-body-limit".into())}if bytes.is_empty(){return Ok(true)}let size=state.current_size.checked_add(u32::try_from(bytes.len()).map_err(|_|"layout-export-output-limit")?).ok_or("layout-export-output-limit")?;if !admit(output,bytes.len(),bytes.len(),work)?{return Ok(false)}let crc=crate::crc32_update(state.current_crc,bytes);output.append(bytes,work)?;state.current_crc=crc;state.current_size=size;Ok(true)}
pub fn finish(state:&mut ZipState,output:&mut ChunkRope,work:&mut OutputWork)->Result<bool,String>{let member=state.current.ok_or("layout-export-package-no-entry")?;if state.count>=3{return Err("layout-export-package-entry-state".into())}if !admit(output,16,0,work)?{return Ok(false)}let entry=ZipEntry{member,crc:state.current_crc,size:state.current_size,offset:state.current_offset};output.append(Fragment::descriptor(entry).bytes(),work)?;state.entries[state.count]=Some(entry);state.count+=1;state.current=None;Ok(true)}
pub fn central(entry:ZipEntry,output:&mut ChunkRope,work:&mut OutputWork)->Result<bool,String>{if !admit(output,46+entry.member.name().len(),0,work)?{return Ok(false)}output.append(Fragment::central(entry).bytes(),work)?;Ok(true)}
pub fn end(state:&ZipState,output:&mut ChunkRope,central_offset:u32,work:&mut OutputWork)->Result<bool,String>{if state.current.is_some()||state.count!=3{return Err("layout-export-package-entry-state".into())}let end=u32::try_from(output.len).map_err(|_|"layout-export-output-limit")?;let size=end.checked_sub(central_offset).ok_or("layout-export-package-central-offset")?;if !admit(output,22,0,work)?{return Ok(false)}output.append(Fragment::end(state.count as u16,size,central_offset).bytes(),work)?;Ok(true)}

/// 🧾️ A completed local asset record retained by the caller for ordered central-directory replay.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct AssetEntry{digest:[u8;32],crc:u32,size:u32,offset:u32,ordinal:u16}
impl AssetEntry{pub fn digest(self)->[u8;32]{self.digest}pub fn member_name(self)->[u8;71]{asset_name(self.digest)}pub fn crc(self)->u32{self.crc}pub fn size(self)->u32{self.size}pub fn ordinal(self)->u16{self.ordinal}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct CurrentAsset{digest:[u8;32],expected_crc:u32,expected_size:u32,crc:u32,size:u32,offset:u32}
/// 🗂️ Owns the local-member, central-directory and end transitions without owning asset bytes.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct ZipAssetState{current:Option<CurrentAsset>,count:u16,central_offset:Option<u32>,central_count:u16,local_hash:[u8;32],central_hash:[u8;32],ended:bool}
impl ZipAssetState{pub fn asset_count(&self)->u16{self.count}pub fn ended(&self)->bool{self.ended} pub fn ready_for_manifest(&self)->bool{self.current.is_none()&&self.central_offset.is_none()&&!self.ended}}
fn asset_name(digest:[u8;32])->[u8;71]{let mut name=[0u8;71];name[..7].copy_from_slice(b"assets/");const HEX:&[u8;16]=b"0123456789abcdef";for(index,byte)in digest.iter().enumerate(){name[7+2*index]=HEX[(byte>>4)as usize];name[8+2*index]=HEX[(byte&15)as usize];}name}
fn asset_chain(previous:[u8;32],entry:AssetEntry)->[u8;32]{let mut hash=semio_framework_hash::Sha256::new();hash.update(&previous);hash.update(&entry.digest);hash.update(&entry.crc.to_le_bytes());hash.update(&entry.size.to_le_bytes());hash.update(&entry.offset.to_le_bytes());hash.update(&entry.ordinal.to_le_bytes());hash.finalize()}
const ASSET_CHAIN_COPY:usize=512;
/// 📏️ Stored asset local header including its content-addressed name.
pub const ASSET_LOCAL_HEADER_BYTES:usize=30+71;
/// 📏️ Stored asset data descriptor width.
pub const ASSET_DESCRIPTOR_BYTES:usize=16;
/// 📏️ Stored asset central header including its content-addressed name.
pub const ASSET_CENTRAL_HEADER_BYTES:usize=46+71;
/// ⛽️ Quotes the copied bytes needed for a nonempty asset data turn, excluding output preparation.
pub fn asset_data_copy_demand(length:usize)->Option<usize>{if length==0{return Some(0)}if length>crate::OUTPUT_CHUNK_BYTES{return None}METADATA.checked_add(size_of::<ZipAssetState>()*2)?.checked_add(length.checked_mul(2)?)?.checked_add(size_of::<usize>()*3)}
fn asset_admit(output:&ChunkRope,length:usize,inspection:usize,work:&mut OutputWork)->Result<bool,String>{admit(output,length,inspection+size_of::<ZipAssetState>()*2,work)}
/// 📥️ Begins one content-addressed member using already checked source metadata.
pub fn asset_begin(state:&mut ZipAssetState,metadata:&ZipState,output:&mut ChunkRope,digest:[u8;32],crc:u32,size:u32,work:&mut OutputWork)->Result<bool,String>{
 if !matches!(metadata.count, 2 | 3)||metadata.current.is_some()||state.current.is_some()||state.central_offset.is_some()||state.ended||state.count>=u16::MAX-4{return Err("layout-export-package-asset-state".into())}
 let offset=u32::try_from(output.len).map_err(|_|"layout-export-output-limit")?;let name=asset_name(digest);if !asset_admit(output,ASSET_LOCAL_HEADER_BYTES,0,work)?{return Ok(false)}output.append(Fragment::local_named(&name).bytes(),work)?;state.current=Some(CurrentAsset{digest,expected_crc:crc,expected_size:size,crc:0,size:0,offset});Ok(true)
}
/// 🧱️ Appends one original borrowed source chunk and independently verifies its ZIP CRC.
pub fn asset_data(state:&mut ZipAssetState,output:&mut ChunkRope,bytes:&[u8],work:&mut OutputWork)->Result<bool,String>{
 let current=state.current.ok_or("layout-export-package-no-asset")?;if bytes.len()>crate::OUTPUT_CHUNK_BYTES{return Err("layout-export-package-body-limit".into())}if bytes.is_empty(){return Ok(true)}let size=current.size.checked_add(u32::try_from(bytes.len()).map_err(|_|"layout-export-output-limit")?).ok_or("layout-export-output-limit")?;if size>current.expected_size{return Err("layout-export-package-asset-extent".into())}if !asset_admit(output,bytes.len(),bytes.len(),work)?{return Ok(false)}let crc=crate::crc32_update(current.crc,bytes);output.append(bytes,work)?;let asset=state.current.as_mut().unwrap();asset.crc=crc;asset.size=size;Ok(true)
}
/// ✅️ Completes the member only when the streamed extent and CRC match the source scan.
pub fn asset_finish(state:&mut ZipAssetState,output:&mut ChunkRope,work:&mut OutputWork)->Result<Option<AssetEntry>,String>{
 let current=state.current.ok_or("layout-export-package-no-asset")?;if current.size!=current.expected_size||current.crc!=current.expected_crc{return Err("layout-export-package-asset-checksum".into())}if !asset_admit(output,ASSET_DESCRIPTOR_BYTES,ASSET_CHAIN_COPY,work)?{return Ok(None)}let entry=AssetEntry{digest:current.digest,crc:current.crc,size:current.size,offset:current.offset,ordinal:state.count};let mut f=Fragment::new();f.u32(0x08074b50);f.u32(entry.crc);f.u32(entry.size);f.u32(entry.size);output.append(f.bytes(),work)?;state.local_hash=asset_chain(state.local_hash,entry);state.current=None;state.count+=1;Ok(Some(entry))
}
/// 🗃️ Emits the next metadata central record and starts the central-directory owner.
pub fn asset_central_metadata(state:&mut ZipAssetState,metadata:&ZipState,output:&mut ChunkRope,work:&mut OutputWork)->Result<bool,String>{
 if metadata.count!=3||metadata.current.is_some()||state.current.is_some()||state.ended||state.central_count>=3{return Err("layout-export-package-central-state".into())}let entry=metadata.entry(state.central_count as usize).ok_or("layout-export-package-entry-state")?;let offset=u32::try_from(output.len).map_err(|_|"layout-export-output-limit")?;if !asset_admit(output,46+entry.member.name().len(),0,work)?{return Ok(false)}output.append(Fragment::central(entry).bytes(),work)?;if state.central_offset.is_none(){state.central_offset=Some(offset)}state.central_count+=1;Ok(true)
}
/// 📚️ Replays each caller-owned local entry in its original ordinal order.
pub fn asset_central(state:&mut ZipAssetState,entry:AssetEntry,output:&mut ChunkRope,work:&mut OutputWork)->Result<bool,String>{
 if state.ended||state.central_offset.is_none()||state.central_count<3||state.central_count-3!=entry.ordinal||entry.ordinal>=state.count{return Err("layout-export-package-central-state".into())}let name=asset_name(entry.digest);if !asset_admit(output,ASSET_CENTRAL_HEADER_BYTES,ASSET_CHAIN_COPY,work)?{return Ok(false)}output.append(Fragment::central_named(&name,entry.crc,entry.size,entry.offset).bytes(),work)?;state.central_hash=asset_chain(state.central_hash,entry);state.central_count+=1;Ok(true)
}
/// 🏁️ Seals the directory after every local record has been replayed.
pub fn asset_end(state:&mut ZipAssetState,output:&mut ChunkRope,work:&mut OutputWork)->Result<bool,String>{
 let offset=state.central_offset.ok_or("layout-export-package-central-state")?;if state.ended||state.current.is_some()||state.central_count!=state.count+3||state.local_hash!=state.central_hash{return Err("layout-export-package-central-state".into())}let end=u32::try_from(output.len).map_err(|_|"layout-export-output-limit")?;let size=end.checked_sub(offset).ok_or("layout-export-package-central-offset")?;if !asset_admit(output,22,0,work)?{return Ok(false)}output.append(Fragment::end(state.central_count,size,offset).bytes(),work)?;state.ended=true;Ok(true)
}

/// 📄️ The finished local record of one page file, replayed into the central directory.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct PageEntry{pub page:u16,crc:u32,size:u32,offset:u32}
/// 📏️ Bytes of one record in the caller's record buffer.
pub const PAGE_RECORD_BYTES:usize=16;
/// 🗂️ The cursor of a download with one stored file per page; the records and the names stay with the caller.
#[derive(Clone,Debug,Default)]
pub struct PageZipState{current:PageEntry,count:usize,open:bool,central:usize,central_offset:u32}
impl PageZipState{
 pub fn open(&self)->bool{self.open}
 pub fn count(&self)->usize{self.count}
 /// 🧭️ The next record the central directory lacks.
 pub fn pending_central(&self,records:&[u8])->Option<PageEntry>{(self.central<self.count).then(||{let at=self.central*PAGE_RECORD_BYTES;let word=|from:usize|u32::from_le_bytes([records[at+from],records[at+from+1],records[at+from+2],records[at+from+3]]);PageEntry{page:word(0) as u16,crc:word(4),size:word(8),offset:word(12)}})}
}
/// 📥️ Starts the stored file of one page; every byte appended until [`page_finish`] belongs to it.
pub fn page_begin(state:&mut PageZipState,output:&mut ChunkRope,page:u16,name:&[u8],work:&mut OutputWork)->Result<bool,String>{
 if state.open||state.central!=0||name.len()>80{return Err("layout-export-page-archive-state".into())}let offset=u32::try_from(output.len).map_err(|_|"layout-export-output-limit")?;if !admit(output,30+name.len(),0,work)?{return Ok(false)}output.append(Fragment::local_named(name).bytes(),work)?;state.current=PageEntry{page,crc:0,size:0,offset};state.open=true;output.begin_member();Ok(true)
}
/// ✅️ Seals the open page file with its checksum and extent.
pub fn page_finish(state:&mut PageZipState,records:&mut Vec<u8>,output:&mut ChunkRope,work:&mut OutputWork)->Result<bool,String>{
 if !state.open||records.len()!=state.count*PAGE_RECORD_BYTES||records.capacity()-records.len()<PAGE_RECORD_BYTES{return Err("layout-export-page-archive-state".into())}if !admit(output,16,0,work)?{return Ok(false)}let(crc,size)=output.end_member()?;for word in [u32::from(state.current.page),crc,size,state.current.offset]{records.extend_from_slice(&word.to_le_bytes());}let mut fragment=Fragment::new();fragment.u32(0x08074b50);fragment.u32(crc);fragment.u32(size);fragment.u32(size);output.append(fragment.bytes(),work)?;state.open=false;state.count+=1;Ok(true)
}
/// 🗃️ Writes the next central-directory record under the name its local record used.
pub fn page_central(state:&mut PageZipState,records:&[u8],output:&mut ChunkRope,name:&[u8],work:&mut OutputWork)->Result<bool,String>{
 let entry=state.pending_central(records).ok_or("layout-export-page-archive-state")?;if state.open||name.len()>80{return Err("layout-export-page-archive-state".into())}let offset=u32::try_from(output.len).map_err(|_|"layout-export-output-limit")?;if !admit(output,46+name.len(),0,work)?{return Ok(false)}output.append(Fragment::central_named(name,entry.crc,entry.size,entry.offset).bytes(),work)?;if state.central==0{state.central_offset=offset}state.central+=1;Ok(true)
}
/// 🏁️ Seals the archive after every record has been replayed.
pub fn page_end(state:&PageZipState,output:&mut ChunkRope,work:&mut OutputWork)->Result<bool,String>{
 if state.open||state.count==0||state.central!=state.count{return Err("layout-export-page-archive-state".into())}let end=u32::try_from(output.len).map_err(|_|"layout-export-output-limit")?;let size=end.checked_sub(state.central_offset).ok_or("layout-export-package-central-offset")?;if !admit(output,22,0,work)?{return Ok(false)}output.append(Fragment::end(state.count as u16,size,state.central_offset).bytes(),work)?;Ok(true)
}
#[cfg(test)]#[path="🧪️tests/🦀️.rs"]mod tests;
#[cfg(test)]#[path="🧪️tests/🔗️asset.rs"]mod asset_tests;
