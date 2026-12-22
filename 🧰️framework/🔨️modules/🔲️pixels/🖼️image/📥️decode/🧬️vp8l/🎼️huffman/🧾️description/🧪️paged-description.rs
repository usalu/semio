//! 🧪️ Paged normal Huffman descriptions match the authored neutral oracle.
use super::*;
use semio_framework_value::{paged::PagedBytes, retained_clone::AuthoringWallet, RetainedCloneGrant};

#[test]
fn paged_description_matches_imageio_normal_roster() {
    let payload = [0x2f,0,0,0,0,0,0x01,0x12,0x09,0x11,0xfd,0x0f];
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️normal-roster.json")).unwrap();
    let expected = &fixture["valid"][0];
    let mut bytes=vec![0u8;4110]; bytes[4094..4106].copy_from_slice(&payload);
    let mut source=PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
    let grant=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:8192,maximum_depth:64};
    let mut wallet=AuthoringWallet::new(grant,1_000_000); let mut roster=[0xffu8;256];
    {
        let base=4094*8; let (mut owner,_) = wallet.run(grant,size_of::<PagedHuffmanDescription<'_,'_,8192>>() as u64,|effect|PagedHuffmanDescription::admit(&source,base+43,base+96,&mut roster,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let mut denied_source=false;
        for _ in 0..10000 {
            if owner.outcome().is_some() { break; }
            let (items,copy,work,depth)=owner.next_demand().unwrap();
            if !denied_source && depth>1 { let denied=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_depth:1,..grant}; let before=owner.frontier(); assert!(wallet.run(denied,work,|effect|owner.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none()); assert_eq!(owner.frontier(),before); assert!(wallet.run(grant,work-1,|effect|owner.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none()); assert_eq!(owner.frontier(),before); denied_source=true; }
            let exact=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_depth:depth,..grant}; wallet.run(exact,work,|effect|owner.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        }
        assert!(denied_source); assert_eq!(owner.outcome(),Some(Ok(base+expected["end_tokens"].as_u64().unwrap() as usize)));
        let mut slot=Some(owner); let (_,next)=wallet.run(grant,65536,|effect|PagedHuffmanDescription::finish(&mut slot,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap().0;
        assert_eq!(next,base+expected["end_tokens"].as_u64().unwrap() as usize);
    }
    assert_eq!(&roster[..5],&[1,0,0,0,1]); assert!(roster[5..].iter().all(|length|*length==0));
    while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
}

#[test]
fn paged_simple_description_matches_neutral() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️simple-prefix.json")).unwrap();
    let grant=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:8192,maximum_depth:64};
    let mut wallet=AuthoringWallet::new(grant,1_000_000);
    for row in fixture["valid"].as_array().unwrap() {
        let bits=row["bits"].as_array().unwrap(); let mut bytes=vec![0u8;4098]; let start=4095*8+5; bytes[start/8] |= 1 << (start%8);
        for (index,bit) in bits.iter().enumerate() { let at=start+1+index; bytes[at/8] |= (bit.as_u64().unwrap() as u8) << (at%8); }
        let mut source=PagedBytes::<8192>::try_from_slice(&bytes).unwrap(); let alphabet=row["alphabet"].as_u64().unwrap() as usize; let mut roster=vec![0xff;alphabet];
        {
            let birth=size_of::<PagedHuffmanDescription<'_,'_,8192>>() as u64;
            let (mut owner,_) = wallet.run(grant,birth,|effect|PagedHuffmanDescription::admit(&source,start,start+1+bits.len(),&mut roster,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            for _ in 0..10000 { if owner.outcome().is_some() { break; } let (_,_,work,_)=owner.next_demand().unwrap(); wallet.run(grant,work,|effect|owner.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            assert!(owner.outcome().unwrap().is_ok()); let mut slot=Some(owner);
            let ((tree,next),_) = wallet.run(grant,65536,|effect|PagedHuffmanDescription::finish(&mut slot,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            assert_eq!(next,start+1+bits.len()); assert!(tree.ready()); assert_eq!(tree.active_symbols(),row["symbols"].as_array().unwrap().len());
        }
        while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
    }
}
