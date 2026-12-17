//! 🪪️ Fixed-size file metadata carried by one authenticated original-media loan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct OriginalMediaMetadata { name:[u8;1020],name_len:u16,media_type:[u8;255],media_type_len:u8 }
impl OriginalMediaMetadata {
 pub fn valid(name:&str,media_type:&str)->bool{
  let valid_token=|part:&str|{let mut bytes=part.bytes();let alnum=|byte:u8|byte.is_ascii_lowercase()||byte.is_ascii_digit();bytes.next().is_some_and(alnum)&&bytes.all(|byte|alnum(byte)||matches!(byte,b'.'|b'+'|b'-'))};
  !name.is_empty()&&name.chars().take(256).count()<=255&&name.len()<=1020&&media_type.len()<=255&&media_type.split_once('/').is_some_and(|(a,b)|valid_token(a)&&valid_token(b))
 }
 pub fn new(name:&str,media_type:&str)->Option<Self>{
  if !Self::valid(name,media_type){return None;}
  let mut result=Self{name:[0;1020],name_len:name.len() as u16,media_type:[0;255],media_type_len:media_type.len() as u8};
  result.name[..name.len()].copy_from_slice(name.as_bytes());result.media_type[..media_type.len()].copy_from_slice(media_type.as_bytes());Some(result)
 }
 pub fn name(&self)->&str{std::str::from_utf8(&self.name[..self.name_len as usize]).expect("metadata is captured from UTF-8")}
 pub fn media_type(&self)->&str{std::str::from_utf8(&self.media_type[..self.media_type_len as usize]).expect("media type is captured from UTF-8")}
 pub fn copy_work(name:&str,media_type:&str)->Option<u64>{u64::try_from(name.len().checked_add(media_type.len())?.checked_mul(3)?.checked_add(std::mem::size_of::<Self>())?).ok()}
}
