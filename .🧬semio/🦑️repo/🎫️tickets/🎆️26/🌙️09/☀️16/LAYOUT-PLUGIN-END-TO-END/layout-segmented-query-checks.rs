fn encode(view:GuestRelayBytes<'_>, alternate:Option<GuestRelayBytes<'_>>) -> Vec<u8> {
    let mut input=GuestRelayInferenceInput::new();
    assert!(!input.encode_bytes_step(view,&mut turn()).unwrap());
    if let Some(alternate) = alternate { assert!(input.encode_bytes_step(alternate,&mut turn()).is_err()); }
    let mut ready=false;
    for _ in 0..4 { ready=input.encode_bytes_step(view,&mut turn()).unwrap(); if ready {break} }
    if !ready {
        let before=input.unit.input.as_ref().map(Vec::len);
        let mut cancelled=turn();
        cancelled.cancelled=true;
        assert!(!input.encode_bytes_step(view,&mut cancelled).unwrap());
        assert_eq!(input.unit.input.as_ref().map(Vec::len),before);
    }
    for _ in 0..5000 {
        if ready { return input.unit.input.take().unwrap(); }
        let before=input.unit.input.as_ref().map(Vec::len).unwrap_or(0);
        ready=input.encode_bytes_step(view,&mut turn()).unwrap();
        let after=input.unit.input.as_ref().map(Vec::len).unwrap_or(0);
        assert!(after-before<=16_384);
    }
    panic!("native framing did not settle");
}

fn main() {
    let data:&[u8]=b"single";
    let view=GuestRelayBytes::from_slice(data);
    let framed=encode(view,None);
    assert_eq!(&framed[40+"layout.original-query".len()..],data);
    assert!(GuestRelayBytes::from_slices(&[data;9]).is_none());
    let with_empty: [&[u8];4]=[&[],b"a",&[],b"bc"];
    let bytes=GuestRelayBytes::from_slices(&with_empty).unwrap();
    assert_eq!(bytes.tail(0),Some(&b"a"[..]));
    assert_eq!(bytes.tail(1),Some(&b"bc"[..]));
    assert_eq!(bytes.tail(3),Some(&[][..]));
    assert!(bytes.tail(4).is_none());
    for &(name,doc,link,pack,spr,expected) in CASES {
        let pair=ArtifactPair{pack:vec![0x23;pack],spr:vec![0x41;spr]};
        let pack_address=pair.pack.as_ptr();
        let spr_address=pair.spr.as_ptr();
        let result=query_frame(pair,doc,link);
        assert_eq!(result.is_ok(),expected,"{name}");
        let Ok(frame)=result else {println!("{name} rejected");continue};
        assert_eq!(frame.pair.pack.as_ptr(),pack_address);
        assert_eq!(frame.pair.spr.as_ptr(),spr_address);
        let parts=frame.parts();
        let different=frame.parts();
        let view=GuestRelayBytes::from_slices(&parts).unwrap();
        let other=GuestRelayBytes::from_slices(&different).unwrap();
        let job=encode(view,Some(other));
        let header=OriginalJobSourceWireHeader::read(&job[..40],job.len()).unwrap();
        assert_eq!(header.job,89);
        let (offset,length)=header.field_range(1).unwrap().unwrap();
        let parsed=OriginalQueryWire::parse(&job[offset..offset+length]).unwrap();
        assert_eq!((parsed.document,parsed.link),(doc,link));
        assert_eq!(parsed.pack,frame.pair.pack);
        assert_eq!(parsed.spr,frame.pair.spr);
        if name=="short-layout" {
            println!("short-bytes:{}",job.iter().map(|b|format!("{b:02x}")).collect::<String>());
        }
        println!("{name} {length}");
    }
}
