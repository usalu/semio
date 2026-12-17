//! 🪪️ A bounded typed intent check; it does not authenticate a replacement authority.
#[derive(Debug,PartialEq,Eq)]
pub struct ReplacementOrigin<'a>{pub receiver:u32,pub operation:&'a str,pub generation:&'a str,pub sequence:u32,pub attempt:u32}
#[derive(Debug,PartialEq,Eq)]
pub struct ReplacementIntent<'a>{pub origin:ReplacementOrigin<'a>,pub clear_interaction_domains:[&'a str;2]}
fn canonical_u64(value:&str)->bool{!value.is_empty()&&(value=="0"||!value.starts_with('0'))&&value.bytes().all(|byte|byte.is_ascii_digit())&&value.parse::<u64>().is_ok()}
pub fn validate(intent:&ReplacementIntent<'_>)->bool{canonical_u64(intent.origin.operation)&&canonical_u64(intent.origin.generation)&&intent.clear_interaction_domains==["strokes","points"]}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn exact_origin_and_domains(){
  let mut intent=ReplacementIntent{origin:ReplacementOrigin{receiver:7,operation:"9007199254740993",generation:"9",sequence:2,attempt:1},clear_interaction_domains:["strokes","points"]};
  assert!(validate(&intent));intent.origin.operation="18446744073709551615";assert!(validate(&intent));intent.origin.operation="18446744073709551616";assert!(!validate(&intent));intent.origin.operation="09";assert!(!validate(&intent));intent.origin.operation="9";intent.clear_interaction_domains=["points","strokes"];assert!(!validate(&intent));
 }
}
