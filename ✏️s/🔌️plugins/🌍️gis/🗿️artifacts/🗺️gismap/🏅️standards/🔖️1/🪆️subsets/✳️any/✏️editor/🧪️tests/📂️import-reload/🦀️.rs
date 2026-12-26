//! 📂️ A saved document holding one large import opens in work that grows only linearly with the import: the difference
//! between two imports cancels what the document itself and its composed members cost.

use crate::unit_tests::context::{app, close, dispatch, Gis2dTestApp};
use semio_plugin::artifact_app_laws::{admit_document_archive_load, arm_host_turn_fuel, arm_host_turn_grant, dispatch_fixture_action, fixture_identity, meta, settle_document_archive_load_observed};
use semio_plugin::PluginApp;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::transfer::import_map_file_content;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::Gis2dCommand;

const LOAD_OPERATION: u64 = 4_242;

#[semio_framework_async_macros::async_test]
async fn a_saved_import_batch_reopens_in_bounded_work_per_mutation() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).expect("cases");
    let bound = u128::from(cases["maximumWorkPerAddedMutation"].as_u64().expect("bound"));
    let mut measured = Vec::<(u128, u128)>::new();
    for batch in cases["batches"].as_array().expect("batches") {
        let imported = batch.as_u64().expect("batch") as usize;
        let rows = (0..imported).map(|index| format!("stop {index},50.6,5.57\n")).collect::<String>();
        let mut saved = app().await;
        dispatch(&mut saved, Gis2dCommand::ImportMapFileContent(import_map_file_content::ImportMapFileContent { name: "stops.csv".into(), payload: format!("name,lat,lon\n{rows}") })).await;
        let expected = saved.snapshot().expect("saved snapshot");
        let archive = PluginApp::document_archive(&saved.0).await.expect("archive");
        eprintln!("[reload {imported}] pack={} spr={} members={}", archive.parent_pack.len(), archive.parent_spr.len(), archive.members.len());
        let mut opened = app().await;
        admit_document_archive_load(&mut opened.0, LOAD_OPERATION, archive, opened.1.cx()).expect("admission");
        let started = std::time::Instant::now();
        let mut last = started;
        let mut stages = std::collections::BTreeMap::<String, (u64, u128, u128)>::new();
        let mut work = 0u128;
        let measure = settle_document_archive_load_observed(&mut opened.0, LOAD_OPERATION, &mut fixture_identity(), opened.1.cx(), |_, stage, spent| {
            let now = std::time::Instant::now();
            let row = stages.entry(stage.to_string()).or_default();
            *row = (row.0 + 1, row.1 + spent, row.2 + now.duration_since(last).as_micros());
            last = now;
            work += spent;
        })
        .await;
        for (stage, (polls, spent, micros)) in &stages {
            eprintln!("[reload {imported}] stage={stage} polls={polls} work={spent} ms={}", micros / 1000);
        }
        let measure = measure.expect("the saved document opens");
        eprintln!("[reload {imported}] polls={} work={work} ms={}", measure.polls, started.elapsed().as_millis());
        assert_eq!(opened.snapshot().expect("opened snapshot"), expected);
        measured.push((imported as u128, work));
        close(&mut opened);
        close(&mut saved);
    }
    let ((few, little), (many, much)) = (measured[0], measured[measured.len() - 1]);
    assert!(much.saturating_sub(little) <= (many - few) * bound, "{few} mutations took {little} work units, {many} took {much}");
}

/// 📤️ Imports `count` points as one CSV file, named from `first`: a GeoJSON file of 900 points exceeds the command
/// wire a fixture dispatch admits.
async fn import(app: &mut Gis2dTestApp, first: usize, count: usize) {
    let rows = (first..first + count).map(|index| format!("stop {index},50.6,5.57\n")).collect::<String>();
    dispatch(app, Gis2dCommand::ImportMapFileContent(import_map_file_content::ImportMapFileContent { name: "stops.csv".into(), payload: format!("name,lat,lon\n{rows}") })).await;
}

/// 📂️ Saves `saved` and opens the archive in a fresh app under the turn grant a browser actor issues, with fuel and a
/// standing clock so large that only the grant can end a poll. Fails once a hydrating poll burns half its fuel, which a
/// refused release does when it counts as progress, or once the load releases nothing for `patience` polls.
async fn reopen(saved: &mut Gis2dTestApp, patience: usize, release: usize, fuel: u64) -> Gis2dTestApp {
    let archive = PluginApp::document_archive(&saved.0).await.expect("archive");
    let mut opened = app().await;
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_release_bytes: release, ..semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance };
    let _host = arm_host_turn_grant(grant);
    let _fuel = arm_host_turn_fuel(fuel);
    admit_document_archive_load(&mut opened.0, LOAD_OPERATION, archive, opened.1.cx()).expect("admission");
    let mut still = (String::new(), 0usize);
    settle_document_archive_load_observed(&mut opened.0, LOAD_OPERATION, &mut fixture_identity(), opened.1.cx(), |app, _, spent| {
        let diagnostic = PluginApp::document_load_diagnostic(app, grant);
        let hydration = diagnostic.find("hydration[").map_or("", |at| &diagnostic[at..]);
        assert!(hydration.is_empty() || spent < u128::from(fuel / 2), "one poll spent half its fuel while the grant was refused: {hydration}");
        if hydration.is_empty() || hydration != still.0 {
            still = (hydration.to_owned(), 0);
        } else {
            still.1 += 1;
            assert!(still.1 < patience, "the load stands still: {hydration}");
        }
    })
    .await
    .expect("the saved document opens");
    opened
}

#[semio_framework_async_macros::async_test]
async fn a_document_of_several_import_batches_and_an_undo_reopens_under_the_browser_turn_grant() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).expect("cases");
    let count = |value: &serde_json::Value| value.as_u64().expect("count") as usize;
    let stacked = &cases["stacked"];
    let patience = count(&stacked["maximumPollsWithoutRelease"]);
    let release = count(&stacked["turnReleaseBytes"]);
    let fuel = stacked["turnFuel"].as_u64().expect("fuel");
    let mut first = app().await;
    let mut imported = count(&stacked["first"]);
    import(&mut first, 0, imported).await;
    let mut second = reopen(&mut first, patience, release, fuel).await;
    for batch in stacked["then"].as_array().expect("batches") {
        import(&mut second, imported, count(batch)).await;
        imported += count(batch);
    }
    for _ in 0..count(&stacked["undos"]) {
        dispatch_fixture_action(&mut second.0, "undo", None, &meta("local"), &mut fixture_identity(), second.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("undo");
    }
    let expected = second.snapshot().expect("saved snapshot");
    let mut third = reopen(&mut second, patience, release, fuel).await;
    assert_eq!(third.snapshot().expect("opened snapshot"), expected);
    close(&mut third);
    close(&mut second);
    close(&mut first);
}

/// 📸️ A saved document opens in work and polls bounded by the bytes of its composed members. One poll runs a batch of
/// member steps, so the load is measured as a whole.
#[semio_framework_async_macros::async_test]
async fn each_member_snapshot_decodes_in_bounded_work_and_polls_per_byte() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).expect("cases");
    let bounds = &cases["memberSnapshot"];
    let units = u128::from(bounds["maximumUnitsPerByte"].as_u64().expect("units"));
    let polls = u128::from(bounds["maximumPollsPerKilobyte"].as_u64().expect("polls"));
    let mut saved = app().await;
    import(&mut saved, 0, bounds["imported"].as_u64().expect("imported") as usize).await;
    let archive = PluginApp::document_archive(&saved.0).await.expect("archive");
    let bytes = archive.members.iter().map(|member| member.envelope_pack.len() as u128).collect::<Vec<_>>();
    let mut opened = app().await;
    admit_document_archive_load(&mut opened.0, LOAD_OPERATION, archive, opened.1.cx()).expect("admission");
    let (mut work, mut count) = (0u128, 0u128);
    settle_document_archive_load_observed(&mut opened.0, LOAD_OPERATION, &mut fixture_identity(), opened.1.cx(), |_, _, spent| (work, count) = (work + spent, count + 1))
        .await
        .expect("the saved document opens");
    let (members, length) = (bytes.len(), bytes.into_iter().sum::<u128>());
    eprintln!("[{members} members] bytes={length} work={work} polls={count}");
    assert!(members > 0 && count > 0, "the document composes members and loads over polls");
    assert!(work <= length * units, "{work} work units for {length} member bytes");
    assert!(count * 1024 <= length.max(1024) * polls, "{count} polls for {length} member bytes");
    close(&mut opened);
    close(&mut saved);
}
