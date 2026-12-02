//! 🧪️ Tests for the ticket-only borrowed shared-member verifier.
include!("xlsx-shared-member-verifier.rs");
#[cfg(test)] mod tests {
    use super::*;
    fn split_list(value:&str)->Vec<&str>{if value=="-"{vec![]}else{value.split(';').collect()}}
    #[test] fn matches_independent_neutral_cases_under_small_grants() {
        for record in include_str!("🗑️generated/shared-members.tsv").lines(){
            let fields:Vec<_>=record.split('\t').collect(); let group=fields[1].as_bytes();
            let witnesses:Vec<_>=split_list(fields[2]).into_iter().map(|value|{let v:Vec<_>=value.split(',').collect();Witness { row:v[0].parse().unwrap(),col:v[1].parse().unwrap(),value:v[2].as_bytes() }}).collect();
            let events:Vec<_>=split_list(fields[3]).into_iter().map(|value|{let v:Vec<_>=value.split(',').collect();Cell { row:v[0].parse().unwrap(),col:v[1].parse().unwrap(),group:(v[2]!="=").then_some(v[2].as_bytes()),value:if v[3]=="="{b""}else{v[3].as_bytes()},anchor:v[4]=="1" }}).collect();
            for grant in [1,2,7] {let mut verifier=SharedMemberVerifier::default(); let mut seen=vec![true;witnesses.len()]; let mut index=0; let mut result="unfinished";
                for _ in 0..10000 {let current=events.get(index);match verifier.advance(group,&witnesses,&mut seen,current,grant){ (used,Status::Progress)=>assert!(used<=grant), (used,Status::Ready)=>{assert!(used<=grant);index+=1}, (used,Status::Complete)=>{assert!(used<=grant);result="ok";break},(used,Status::Rejected(error))=>{assert!(used<=grant);result=error;break} }}
                assert_eq!(result,fields[4],"{} grant {}",fields[0],grant);
            }
        }
    }
    #[test] fn rejects_unsorted_witnesses_and_does_not_spend_zero_work() {
        let witnesses=[Witness {row:2,col:1,value:b"x"},Witness {row:1,col:1,value:b"x"}];let mut seen=[true;2];let mut verifier=SharedMemberVerifier::default();
        assert_eq!(verifier.advance(b"7",&witnesses,&mut seen,None,0),(0,Status::Progress));
        assert_eq!(seen,[true,true]); assert_eq!(verifier.advance(b"7",&witnesses,&mut seen,None,2),(2,Status::Rejected("witness")));
    }
}
