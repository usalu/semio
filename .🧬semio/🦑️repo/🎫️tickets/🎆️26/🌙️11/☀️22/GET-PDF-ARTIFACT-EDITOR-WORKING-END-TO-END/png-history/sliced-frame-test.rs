fn check_sliced_frame(data: &[u8], block: usize, baseline: &[u8]) {
    let mut stream = SlicedCompact::new(data.len()).unwrap();
    let mut offered = 0;
    let run = |stream: &mut SlicedCompact, mut input: Option<Vec<u8>>, final_block| {
        let start = input.as_ref().unwrap().as_ptr();
        stream.offer(&mut input,final_block).unwrap();
        assert!(input.is_none());
        assert_eq!(stream.active.as_ref().unwrap().bytes.as_ptr(),start);
        assert!(stream.finished_output().is_none());
        assert_eq!(stream.advance(0),Ok((0,false)));
        loop {
            let (spent,complete) = stream.advance(SLICE_BUDGET).unwrap();
            assert!((1..=SLICE_BUDGET).contains(&spent));
            if complete { break; }
            assert!(stream.finished_output().is_none());
        }
    };
    if data.is_empty() { run(&mut stream,Some(Vec::new()),true); }
    for chunk in data.chunks(block) {
        offered += chunk.len();
        run(&mut stream,Some(chunk.to_vec()),offered==data.len());
    }
    assert_eq!(stream.finished_output().unwrap(),baseline);
    assert_eq!(stream.advance(101),Ok((0,true)));
}

fn check_sliced_controls() {
    let mut stream=SlicedCompact::new(8).unwrap();
    let mut input=Some(b"tiny".to_vec());
    let pointer=input.as_ref().unwrap().as_ptr();
    assert_eq!(stream.offer(&mut input,true),Err(SliceError::Extent));
    assert_eq!(input.as_ref().unwrap().as_ptr(),pointer);
    FAIL.store(1,Ordering::SeqCst);
    assert_eq!(stream.offer(&mut input,false),Err(SliceError::Allocation));
    assert_eq!(input.as_ref().unwrap().as_ptr(),pointer);
    assert_eq!(stream.advance(1),Ok((0,true)));
    stream.offer(&mut input,false).unwrap();
    assert!(input.is_none());
    let mut next=Some(b"more".to_vec());
    let next_ptr=next.as_ref().unwrap().as_ptr();
    assert_eq!(stream.offer(&mut next,true),Err(SliceError::Busy));
    assert_eq!(next.as_ref().unwrap().as_ptr(),next_ptr);
    assert_eq!(stream.advance(2),Ok((2,false)));
    stream.cancel();
    assert!(stream.finished_output().is_none());
    assert_eq!(stream.advance(99),Err(SliceError::Cancelled));
    assert_eq!(stream.offer(&mut next,true),Err(SliceError::Cancelled));
    assert_eq!(next.as_ref().unwrap().as_ptr(),next_ptr);
    assert!(stream.active.is_none()&&stream.history.is_none());
    assert!(stream.compressed.is_empty());

    for target in [0,1] {
        let mut stream=SlicedCompact::new(1024).unwrap();
        let mut input=Some(vec![b'q';1024]);
        stream.offer(&mut input,true).unwrap();
        loop {
            let frame=stream.active.as_ref().unwrap();
            let reached=if target==0{matches!(frame.phase,BlockPhase::Match(_))}
                        else{matches!(frame.phase,BlockPhase::Commit(at) if at>=10)};
            if reached { break; }
            assert_eq!(stream.advance(1),Ok((1,false)));
        }
        assert!(!stream.compressed.is_empty());
        assert!(stream.finished_output().is_none());
        FAIL.store(1,Ordering::SeqCst);
        let advanced=stream.advance(1);
        let untouched_allocator=FAIL.swap(0,Ordering::SeqCst);
        assert_eq!(advanced,Ok((1,false)));
        assert_eq!(untouched_allocator,1);
        stream.cancel();
        assert!(stream.finished_output().is_none());
        assert!(stream.compressed.is_empty()&&stream.active.is_none()&&stream.history.is_none());
    }
}

fn check_sliced_near(baseline: &[u8]) {
    let end=u32::MAX as usize;
    let mut stream=SlicedCompact::new(end).unwrap();
    let history=stream.history.as_mut().unwrap();
    history.total=end-6;
    history.next_insert=end-6;
    for (mut bytes,finish) in [(Some(vec![1,2]),false),(Some(vec![3,1,2,3]),true)] {
        stream.offer(&mut bytes,finish).unwrap();
        while !stream.advance(SLICE_BUDGET).unwrap().1 {}
    }
    assert_eq!(stream.finished_output().unwrap(),baseline);
    assert_eq!(stream.history.as_ref().unwrap().total,end);
}
