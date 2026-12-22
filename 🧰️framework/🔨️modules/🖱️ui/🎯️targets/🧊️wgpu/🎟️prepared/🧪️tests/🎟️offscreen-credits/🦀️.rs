use crate::*;

#[test]
fn offscreen_scene_reserves_and_enforces_both_scoped_credits() {
    let _guard = testing::prepared_process_guard();
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let count = |key: &str| law[key].as_u64().unwrap() as usize;
    let live = PreparedRenderLimits::default();
    assert_eq!(live.max_upload_bytes, count("defaultUploadBytes"));
    assert_eq!(PREPARED_RENDER_COMMAND_PAGES, count("defaultCommandPages"));
    assert_eq!(PREPARED_RENDER_PROCESS_PAGES, count("ledgerPages"));
    let held_pages = || ((PREPARED_RENDER_PROCESS_PERMITS.load(Ordering::Acquire) >> PREPARED_RENDER_PAGE_SHIFT) & PREPARED_RENDER_PAGE_MASK) as usize;
    let before = held_pages();

    let input = PreparedRenderInput::try_new_offscreen_scene(1, 1, DrawList::default()).unwrap_or_else(|rejected| panic!("{}", rejected.fault()));
    assert_eq!(input.limits.max_upload_bytes, count("offscreenUploadBytes"));
    assert_eq!(input.command_page_limit, count("offscreenCommandPages"));
    assert_eq!(held_pages() - before, count("offscreenUploadBytes") / count("ledgerPageBytes") + count("offscreenCommandPages"));
    let mut job = PreparedRenderJob::try_new(input).unwrap_or_else(|rejected| panic!("{}", rejected.fault()));
    let commands = job.commands.as_mut().unwrap();
    let command = PreparedRenderCommand { kind: PreparedRenderCommandKind::Packet, source: 0, digest: 0, draw_cursor: None, packet_overlay: false };
    for _ in 0..count("offscreenCommandPages") * count("commandsPerPage") {
        assert!(commands.try_push(command).is_ok());
    }
    assert!(commands.try_push(command).is_err());
    let usage = PreparedRenderUsage { upload_bytes: count("offscreenUploadBytes"), ..Default::default() };
    let limits = job.input().unwrap().limits;
    assert!(usage.fits(limits));
    assert!(!PreparedRenderUsage { upload_bytes: usage.upload_bytes + 1, ..usage }.fits(limits));
    drop(job);
    testing::drain_abandoned_preparations();
    assert_eq!(held_pages(), before);
}
