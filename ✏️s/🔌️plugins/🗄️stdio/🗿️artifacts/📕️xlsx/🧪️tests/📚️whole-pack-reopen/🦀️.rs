//! 📚️ Reopening a stored Pack of an owner without a declared paged receiver: one stdio artifact per family, every turn cancelled,
//! damaged and oversized Packs refused.
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
use std::future::Future as _;
use semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot;
use pack::snapshot::ArtifactPack;
use semio_plugin_document_media::PagedArchiveParent;

/// 🏭️ The grant production hosts give a turn.
const PRODUCTION: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 64 << 20, maximum_capacity_bytes: 64 << 20, maximum_release_bytes: 64 << 20, maximum_depth: 64 };
const TURNS: usize = 1 << 16;

struct Reopened<P> {
    snapshot: Option<P>,
    turns: usize,
    refusal: Option<String>,
    digest: Option<[u8; 32]>,
}

/// 🔁️ Advances the receiver for at most `cancel_after` turns, then takes the snapshot when it is ready, and closes.
fn reopen<P: ArtifactStoreSnapshot + ArtifactPack + Send + 'static>(pack: &Vec<u8>, cancel_after: usize, grant: RetainedCloneGrant) -> Reopened<P> {
    reopen_source(pack, cancel_after, grant, false)
}

fn reopen_source<P: ArtifactStoreSnapshot + ArtifactPack + Send + 'static>(pack: &Vec<u8>, cancel_after: usize, grant: RetainedCloneGrant, paged: bool) -> Reopened<P> {
    let stock = RetainedCloneGrant { maximum_items: usize::MAX / 2, maximum_copy_bytes: usize::MAX / 2, maximum_capacity_bytes: usize::MAX / 2, maximum_release_bytes: usize::MAX / 2, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), stock, || Some(0), u64::MAX, u64::MAX);
    // the native decoder a document load holds for its whole receipt
    let mut decoder = caller.receipted_decoder(grant);
    let pages = semio_os_kernel::channel::archive_ingress::DocumentArchiveParentPages { pack: if paged { semio_os_kernel::channel::archive_ingress::DocumentArchivePages::try_from_slice(pack).unwrap() } else { Default::default() }, spr: Default::default() };
    let inline = (!paged).then(|| pack.clone());
    let inline_address = inline.as_ref().map(|bytes| bytes.as_ptr());
    let mut parent = PagedArchiveParent::<P>::from_command(pages, inline);
    let (mut turns, mut refusal, mut snapshot, mut digest) = (0, None, None, None);
    assert!(parent.take_verified_pack().is_err());
    // the loop of the mounted host: advance until the receiver is ready, else it ends with a refusal
    while turns < cancel_after && refusal.is_none() && !parent.receiver_ready() {
        let mut failure = None;
        caller
            .turn_with_decoder(grant, &mut decoder, |cx| {
                Ok(parent.advance(cx).unwrap_or_else(|refused| {
                    failure = Some(refused.primary.message().to_string());
                    RetainedCloneProgress::default()
                }))
            })
            .expect("receiving turn");
        refusal = failure;
        if !parent.receiver_ready() { assert!(parent.take_verified_pack().is_err()); }
        turns += 1;
        assert!(turns < TURNS, "the receiver does not end");
    }
    if parent.receiver_ready() && turns < cancel_after {
        parent.take_initial(&mut snapshot, grant).expect("take the snapshot");
        let (original, actual_digest) = parent.take_verified_pack().expect("take the verified original Pack");
        assert_eq!(original.to_vec(), *pack);
        if let Some(address) = inline_address { assert_eq!(original.contiguous().unwrap().as_ptr(), address); }
        if let semio_os_kernel::os_vcs::io::binary::genesis::ArtifactGenesisPack::Paged(mut pages) = original {
            while !pages.cold_retire_page(usize::MAX).expect("test Pack retirement").terminal {}
        }
        assert_eq!(actual_digest, *semio_framework_hash::hash(pack).as_bytes());
        assert!(parent.take_verified_pack().is_err(), "one original Pack transfers only once");
        digest = Some(actual_digest);
    }
    for _ in 0..64 {
        if !parent.has_receiver() {
            break;
        }
        caller
            .turn_with_decoder(grant, &mut decoder, |cx| {
                let _ = cx.with_original_effect(grant, |_, effect| parent.close_receiver(effect))?;
                Ok(())
            })
            .expect("closing turn");
    }
    assert!(!parent.has_receiver(), "the receiver closes after {turns} turns");
    parent.retire_source_cold_for_test();
    drop(parent);
    caller.close_decoder(&mut decoder, grant);
    drop(decoder);
    caller.retire(stock);
    Reopened { snapshot, turns, refusal, digest }
}

/// 🧱️ How a family's Pack tells a truncation: its own framing does (`Framed`), or the Pack is the file itself (`Raw`), any
/// prefix of which is a shorter file. A raw Pack is protected by the lengths of the archive that stores it and, from a folder,
/// by the sealed digest of the ingress; neither the receiver nor the history holds a length or digest of the Pack alone.
#[derive(Clone, Copy, PartialEq)]
enum Framing {
    Framed,
    Raw,
}

/// ⏩️ The value of a future that never waits.
fn ready<T>(future: impl std::future::Future<Output = T>) -> T {
    match std::pin::pin!(future).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!("the codec waits"),
    }
}

/// 🗄️ Storage that lost the end of the stored archive is refused before any receiver sees a Pack.
fn a_truncated_archive_is_refused(family: &str, pack: &[u8]) {
    let archive = semio_os_kernel::DocumentArchivePack { parent_pack: pack.to_vec(), parent_spr: Vec::new(), members: Vec::new() };
    let stored = semio_os_kernel::encode_document_archive_bytes(&archive).expect("encode the archive");
    assert_eq!(ready(semio_os_kernel::decode_document_archive_bytes(&stored)).expect("the whole archive").parent_pack, pack, "{family}");
    for kept in [stored.len() / 2, stored.len() - 1] {
        assert!(ready(semio_os_kernel::decode_document_archive_bytes(&stored[..kept])).is_err(), "{family}: {kept} of {} archive bytes", stored.len());
    }
}

fn law<P: ArtifactStoreSnapshot + ArtifactPack + PartialEq + std::fmt::Debug + Send + 'static>(family: &str, original: P, framing: Framing) {
    let pack = original.encode_pack_with(&Default::default()).expect("encode the stored Pack");
    assert!(pack.len() > 8192, "{family}: the Pack of {} bytes is collected in several turns", pack.len());
    let started = std::time::Instant::now();
    let whole = reopen::<P>(&pack, TURNS, PRODUCTION);
    println!("{family}: {} Pack bytes reopened in {} turns and {:?}", pack.len(), whole.turns, started.elapsed());
    assert_eq!(whole.refusal, None, "{family}");
    assert_eq!(whole.snapshot.as_ref(), Some(&original), "{family}");
    for cut in 0..whole.turns {
        let cancelled = reopen::<P>(&pack, cut, PRODUCTION);
        assert!(cancelled.snapshot.is_none() && cancelled.refusal.is_none(), "{family}: cancelled after {cut} turns");
    }
    a_truncated_archive_is_refused(family, &pack);
    if framing == Framing::Framed {
        let damaged = reopen::<P>(&pack[..pack.len() / 2].to_vec(), TURNS, PRODUCTION);
        assert!(damaged.snapshot.is_none(), "{family}: a damaged Pack yields no snapshot");
        assert!(damaged.refusal.as_deref().is_some_and(|reason| reason.contains("cannot be reopened")), "{family}: {:?}", damaged.refusal);
    }
    let length = semio_os_kernel::DOCUMENT_ARCHIVE_MAXIMUM_BYTES + 1;
    let large = reopen::<P>(&vec![0; length], TURNS, PRODUCTION);
    assert!(large.snapshot.is_none(), "{family}");
    assert!(large.refusal.as_deref().is_some_and(|reason| reason.contains(&length.to_string())), "{family}: {:?}", large.refusal);
}

fn text(rows: usize) -> Vec<String> {
    (0..rows).map(|row| format!("row {row}: {}", row.wrapping_mul(2_654_435_761))).collect()
}

#[test]
fn a_text_artifact_reopens_from_its_pages() {
    use semio_s_artifact_stdio_txt_schema::TxtSnapshot;
    law("txt", TxtSnapshot { lines: text(1_000), ..Default::default() }, Framing::Raw);
}

#[test]
fn a_binary_artifact_reopens_from_its_pages() {
    use semio_s_artifact_stdio_binary_snapshot::standards::v_raw::subsets::any::schema::snapshot::BinarySnapshot;
    law("binary", BinarySnapshot { bytes: (0..32_768_u32).map(|at| (at.wrapping_mul(2_654_435_761) >> 13) as u8).collect(), ..Default::default() }, Framing::Raw);
}

#[test]
fn a_zip_artifact_reopens_from_its_pages() {
    use semio_s_artifact_stdio_zip_inferences::ZipSnapshot;
    law("zip", ZipSnapshot { comment: text(1_000).join("\n"), comment_utf8: true, ..Default::default() }, Framing::Framed);
}

#[test]
fn an_xml_artifact_reopens_from_its_pages() {
    use semio_s_artifact_stdio_xml_snapshot::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_xml_snapshot::XmlSnapshot;
    let rows: String = text(1_000).iter().map(|row| format!("<row>{row}</row>")).collect();
    law("xml", XmlSnapshot { doc: xml_document_from_text(&format!("<rows>{rows}</rows>")).expect("well-formed rows"), ..Default::default() }, Framing::Framed);
}

#[test]
fn a_workbook_reopens_from_its_pages() {
    use semio_s_artifact_stdio_xlsx_base_snapshot_model::standards::v_ecma_376::subsets::base::schema::{
        construction::build_minimal_xlsx,
        snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook},
    };
    let cells = text(1_000).into_iter().enumerate().map(|(row, value)| XlsxCell { row: row as u32 + 1, col: 0, value: XlsxCellValue::InlineString(value) }).collect();
    law("xlsx", build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Rows".into(), cells }], shared_strings: Vec::new() }), Framing::Framed);
}

/// 🌾️ Law: a dense document of very many short values, whose Pack is small against the memory it decodes to, reopens.
#[test]
fn a_dense_document_of_short_values_reopens() {
    use semio_s_artifact_stdio_txt_schema::TxtSnapshot;
    let original = TxtSnapshot { lines: vec!["a".to_string(); 200_000], ..Default::default() };
    let pack = original.encode_pack_with(&Default::default()).expect("encode the stored Pack");
    let reopened = reopen::<TxtSnapshot>(&pack, TURNS, PRODUCTION);
    assert_eq!(reopened.refusal, None, "{} Pack bytes", pack.len());
    assert_eq!(reopened.snapshot, Some(original));
}

/// 🛑️ Law: a receiver that cannot advance ends with a refusal naming the reason, never silently with no snapshot, which the app
/// would show as an empty document in place of the file.
#[test]
fn a_receiver_that_cannot_advance_is_refused() {
    use semio_s_artifact_stdio_txt_schema::TxtSnapshot;
    let original = TxtSnapshot { lines: text(1_000), ..Default::default() };
    let pack = original.encode_pack_with(&Default::default()).expect("encode the stored Pack");
    let starved = reopen::<TxtSnapshot>(&pack, TURNS, RetainedCloneGrant { maximum_capacity_bytes: 1, ..PRODUCTION });
    assert!(starved.snapshot.is_none());
    assert!(starved.refusal.as_deref().is_some_and(|reason| reason.contains("cannot be reopened")), "{:?}", starved.refusal);
}

/// 🔏️ Both retained Pack forms transfer only their complete original digest.
#[test]
fn verified_pack_digest_matches_independent_vectors() {
    use semio_s_artifact_stdio_binary_snapshot::standards::v_raw::subsets::any::schema::snapshot::BinarySnapshot;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🧪️tests/📥️pack-digest.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap().iter().filter(|row| row["length"].as_u64() != Some(0)) {
        let length = row["length"].as_u64().unwrap() as usize;
        let bytes: Vec<u8> = (0..length).map(|index| (index.wrapping_mul(73).wrapping_add(19) % 256) as u8).collect();
        let expected: Vec<u8> = row["blake3"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        for paged in [false, true] {
            let reopened = reopen_source::<BinarySnapshot>(&bytes, TURNS, PRODUCTION, paged);
            assert_eq!(reopened.refusal, None);
            assert_eq!(reopened.snapshot.unwrap().bytes, bytes);
            assert_eq!(reopened.digest.unwrap().as_slice(), expected);
            let cancelled = reopen_source::<BinarySnapshot>(&bytes, 1, PRODUCTION, paged);
            assert!(cancelled.snapshot.is_none() && cancelled.digest.is_none());
        }
    }
}
