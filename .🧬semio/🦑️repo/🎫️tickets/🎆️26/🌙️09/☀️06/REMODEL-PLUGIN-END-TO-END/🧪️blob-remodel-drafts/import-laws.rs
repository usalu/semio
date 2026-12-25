// DRAFT, never compiled. Session laws over import-laws.json; `edits` and `framesAfterUndo` need the app harness (start the
// run by offering, drive, `toolRunFinalize`/`toolRunAbort`, `undo`) and are not written yet.
#[test]
fn import_session_laws() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📥️import/🔣️.json")).expect("fixture");
    let photo = include_bytes!("🧫️fixtures/📥️import/📷️.jpg");
    for case in fixture["cases"].as_array().expect("cases") {
        let files = case["files"].as_array().expect("files");
        let (scene, mailbox, mut session) = (RemodelingSnapshot::default(), BlobMailbox::default(), ImportSession::default());
        let mut notices = 0;
        for (index, kind) in files.iter().enumerate() {
            let bytes = if kind == "ok" { data_url("image/jpeg", photo) } else { data_url("image/jpeg", b"not a picture") };
            let input = ToolRunInput { name: format!("{index}.jpg"), index: index as u32, total: files.len() as u32, bytes };
            notices += session.take(input, &scene, Some(&ViewModel::default())).len();
        }
        let (mut frames, mut minted) = (0, 0);
        for turn in 0.. {
            let (mutations, state) = session.step(&scene, &mailbox, None, 1 << 20, &mut |kind| {
                minted += 1;
                format!("{kind}-{minted}")
            });
            frames += mutations.iter().filter(|mutation| adds_frame(mutation)).count();
            if session.is_done(state) {
                break;
            }
            for request in mailbox.take_requests(32) {
                mailbox.written(request.hash(), true);
            }
            assert!(turn < 1_000, "{}", case["name"]);
        }
        assert_eq!(frames, case["frames"].as_array().expect("frames").len(), "{}", case["name"]);
        assert_eq!(notices, case["notices"].as_u64().expect("notices") as usize, "{}", case["name"]);
    }
}
