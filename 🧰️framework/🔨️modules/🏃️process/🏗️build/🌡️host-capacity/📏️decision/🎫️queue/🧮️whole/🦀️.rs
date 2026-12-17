//! 🧮️ Whole-or-queue constraints for heavy admission.

/// 🪜️ Heavy requests must fund their preferred job count.
pub(super) fn minimum_jobs(heavy:bool,minimum:i64,preferred:i64)->i64{if heavy{preferred}else{minimum}}

/// 📏️ Heavy requests cannot take a partial memory booking.
pub(super) fn shrinking_allowed(heavy:bool)->bool{!heavy}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn shared_whole_or_queue_corpus(){
  for line in include_str!("cases.tsv").lines(){let f:Vec<_>=line.split('\t').collect();let heavy=f[1]=="1";assert_eq!(minimum_jobs(heavy,f[2].parse().unwrap(),f[3].parse().unwrap()),f[4].parse::<i64>().unwrap(),"{}",f[0]);assert_eq!(shrinking_allowed(heavy),f[5]=="1","{}",f[0]);}
 }
}
