#[test]
fn picked_pdf_read_preserves_owner_and_refuses_a_stale_revision() {
    let path = std::env::var_os("SEMIO_PICKED_PDF_FIXTURE").expect("path to the independently validated large PDF");
    let expected = std::fs::read(path).expect("PDF fixture");
    assert_eq!(expected.len(), 657_152);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(801), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    let revision = [0xabu8; 32];
    let initial = OriginalMediaLoan { operation_id: 801, generation: 1, instance_id: 4, document_id: "pdf", base_revision: &revision };
    let bytes = PagedBytes::<{ super::super::super::RAW_MEDIA_BYTES }>::try_from_slice(&expected).unwrap();
    let pointer = bytes.retained_bytes().contiguous_at(0).unwrap().as_ptr();
    let owner = ControlledRetirement::new(bytes).unwrap_or_else(|_| panic!("fixture original owner"));
    let binding = caller.turn(grant(), |cx| Ok(OriginalSourceBinding::borrow(cx))).unwrap();
    let format = OriginalMediaFormatInput::fixture(initial, 0u8, owner).unwrap();
    let mut input = Box::new(OriginalGuestMediaInput { source: binding, input: format, cancelled: false });
    let mut cursor = None;
    assert!(caller.turn(grant(), |cx| PickerPagedRead::admit(&mut input, initial, &mut cursor, cx)).unwrap());
    let mut cursor = cursor.unwrap();
    let mut denied = [0xa5; 256];
    assert_eq!(caller.turn(grant(), |cx| cx.with_original_work_loan(1, u64::MAX, |cx| cursor.advance(&mut input, initial, &mut denied, cx))).unwrap(), None);
    assert_eq!(cursor.position(), 0);
    assert_eq!(denied, [0xa5; 256]);
    let mut offset = 0;
    while offset < expected.len() {
        let mut part = [0u8; 256];
        let count = caller.turn(grant(), |cx| cursor.advance(&mut input, initial, &mut part, cx)).unwrap().expect("funded read");
        assert!(count > 0 && count <= part.len());
        assert_eq!(&part[..count], &expected[offset..offset + count]);
        offset += count;
    }
    assert_eq!(input.input.bytes.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr(), pointer);
    let changed = [0xacu8; 32];
    let stale = OriginalMediaLoan { base_revision: &changed, ..initial };
    assert!(caller.turn(grant(), |cx| cursor.rewind(&mut input, stale, cx)).is_err());
    caller.cancel().cancel_now();
    for _ in 0..100_000 {
        if input.input.bytes.terminal_is_empty() { break; }
        caller.turn(grant(), |cx| cx.with_original_retirement(|cx| input.close(cx))).unwrap();
    }
    assert!(input.input.bytes.terminal_is_empty());
    drop(input);
    caller.retire(grant());
}
