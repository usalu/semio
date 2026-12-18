/// 📸️ Projection capture laws: exact receipt words, bounded pages and state-faithful statuses on both command decoders and the frame codec.

//#region 🔖️ProjectionCapture
fn projection_fixture() -> serde_json::Value { serde_json::from_str(include_str!("../../🧫️fixtures/projection-wire.json")).expect("projection wire fixture") }

fn projection_receipt() -> [u8; 32] {
    let fixture = projection_fixture();
    let bytes: Vec<u8> = fixture["receipt"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    bytes.try_into().expect("a 32-byte receipt")
}

fn paged_decode(bytes: &[u8]) -> Result<AppCommand, String> {
    let mut pages = CommandPageSet::try_new(1).expect("one fixed page");
    pages.try_push(FixedCommandPage::try_copy_from(bytes).expect("projection page")).unwrap_or_else(|(fault, _page)| panic!("admit projection page: {fault:?}"));
    let command = PagedCommand::try_from_pages(pages).unwrap_or_else(|(fault, _pages)| panic!("admit projection command: {fault:?}"));
    let mut cursor = PagedAppCommandDecodeCursor::new(command);
    loop {
        if let Some(decoded) = cursor.step().map_err(|fault| format!("{fault:?}"))? { return Ok(decoded); }
    }
}

#[semio_framework_async_macros::async_test]
async fn projection_commands_round_trip_on_both_decoders_with_exact_receipt_words() {
    let receipt = projection_receipt();
    let commands = [
        AppCommand::BeginProjectionCapture { seq: 1, receipt, maximum_bytes: 1_000_000 },
        AppCommand::PollProjectionCapture { seq: 2, operation: 1 },
        AppCommand::ReadProjectionCapturePage { seq: 3, operation: 1, offset: 4096, maximum_bytes: 65_536 },
        AppCommand::CancelProjectionCapture { seq: 4, operation: 1 },
        AppCommand::AcknowledgeProjectionCapture { seq: 5, operation: 1 },
    ];
    for command in &commands {
        assert_command_round_trips(command).await;
        let bytes = encode_fixture_command(command).await;
        assert_eq!(&paged_decode(&bytes).expect("paged cursor decodes"), command);
    }
    let begin = encode_fixture_command(&commands[0]).await;
    assert_eq!(hex_encode(&begin).await, projection_fixture()["beginHex"].as_str().unwrap());
    assert_eq!(begin[0], 44);
}

#[semio_framework_async_macros::async_test]
async fn projection_page_size_is_bounded_on_encode_and_both_decoders() {
    for maximum_bytes in [0u32, 65_537] {
        assert!(encode_app_command(&AppCommand::ReadProjectionCapturePage { seq: 3, operation: 1, offset: 0, maximum_bytes }).await.is_err());
    }
    for maximum in [0u8, 0x81] {
        let mut bytes = vec![46, 3, 1, 0];
        if maximum == 0 { bytes.push(0) } else { bytes.extend_from_slice(&[0x81, 0x80, 0x04]) }
        assert!(decode_app_command(&bytes).await.is_err());
        assert!(paged_decode(&bytes).is_err());
    }
}

#[semio_framework_async_macros::async_test]
async fn projection_frames_round_trip_and_refuse_inadmissible_fields() {
    let receipt = projection_receipt().to_vec();
    let frames = [
        AppFrame::ProjectionCaptureStatus { in_reply_to: 2, operation: 1, state: 2, completed: 3, total: 3, receipt: receipt.clone(), fault: vec![] },
        AppFrame::ProjectionCaptureStatus { in_reply_to: 2, operation: 1, state: 1, completed: 1, total: 0, receipt: vec![], fault: vec![] },
        AppFrame::ProjectionCaptureStatus { in_reply_to: 2, operation: 1, state: 4, completed: 0, total: 0, receipt: vec![], fault: vec![7, 8] },
        AppFrame::ProjectionCapturePage { in_reply_to: 3, operation: 1, offset: 0, data: vec![7, 8, 9], terminal: true },
        AppFrame::ProjectionCapturePage { in_reply_to: 3, operation: 1, offset: 3, data: vec![], terminal: true },
    ];
    for frame in &frames {
        assert_eq!(&decode_app_frame(&encode_app_frame(frame).await).await.expect("projection frame decodes"), frame);
    }
    let status = |state: u8, receipt: &[u8], fault: &[u8]| { let mut bytes = vec![33, 2, 1, state, 0, 0]; bytes.push(receipt.len() as u8); bytes.extend_from_slice(receipt); bytes.push(fault.len() as u8); bytes.extend_from_slice(fault); bytes };
    assert!(decode_app_frame(&status(2, &[], &[])).await.is_err(), "ready needs its exact receipt");
    assert!(decode_app_frame(&status(1, &receipt, &[])).await.is_err(), "running carries no receipt");
    assert!(decode_app_frame(&status(5, &[], &[])).await.is_err(), "state is bounded");
    assert!(decode_app_frame(&[34, 3, 1, 0, 0, 0]).await.is_err(), "an empty page must end the capture");
}
//#endregion 🔖️ProjectionCapture
