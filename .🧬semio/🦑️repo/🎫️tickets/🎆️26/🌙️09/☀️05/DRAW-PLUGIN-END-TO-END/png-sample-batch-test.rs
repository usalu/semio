use std::convert::TryFrom;
include!("png-sample-batch-candidate.rs");
#[test]
fn neutral_limits_are_preserved(){
    for line in include_str!("png-sample-batch-cases.txt").lines().skip(1) {
        let v:Vec<usize>=line.split('|').map(|x|x.parse().unwrap()).collect();
        assert_eq!(sample_batch_items(v[0],v[1],v[2] as u64),v[3]);
    }
}
#[test]
fn repeated_batches_preserve_order_and_stop_at_cancel(){
    let source:Vec<usize>=(0..2304).collect();
    let mut admitted=Vec::new();let mut turns=0;
    while admitted.len()<source.len(){
        let n=sample_batch_items(source.len()-admitted.len(),64,64);
        admitted.extend_from_slice(&source[admitted.len()..admitted.len()+n]);
        turns+=1;
        if turns==4 {break}
    }
    assert_eq!(admitted,source[..256]);assert_eq!(turns,4);
    while admitted.len()<source.len(){
        let n=sample_batch_items(source.len()-admitted.len(),64,64);
        admitted.extend_from_slice(&source[admitted.len()..admitted.len()+n]);
        turns+=1;
    }
    assert_eq!(admitted,source);assert_eq!(turns,36);
}
