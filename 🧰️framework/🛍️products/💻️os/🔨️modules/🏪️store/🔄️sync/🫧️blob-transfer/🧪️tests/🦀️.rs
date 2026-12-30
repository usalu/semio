//! 🧪️ The shared transfer scenario against a hub modelled as a map that verifies every put.

use super::*;
use semio_framework_pixels_tiles::EncodeJob;
use serde_json::Value;
use std::collections::BTreeMap;

type Blobs = BTreeMap<BlobAddress, Vec<u8>>;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn image(fixture: &Value) -> (TileLink, Blobs) {
    let width = fixture["image"]["width"].as_u64().unwrap() as u32;
    let height = fixture["image"]["height"].as_u64().unwrap() as u32;
    let pixels: Vec<u8> = (0..height).flat_map(|y| (0..width).flat_map(move |x| [x as u8, y as u8, (x / 128 + 5 * (y / 128)) as u8, 255])).collect();
    let mut blobs = Blobs::new();
    let mut job = EncodeJob::new(width, height).unwrap();
    job.step(&pixels, &mut blobs, usize::MAX).unwrap();
    (image_link(&job.result().unwrap()), blobs)
}

#[derive(Default)]
struct Hub {
    held: Blobs,
    puts: usize,
}

impl Hub {
    fn handle(&mut self, request: BlobRequest, flip: bool) -> Vec<BlobReply> {
        match request {
            BlobRequest::Query { request, hashes } => vec![BlobReply::Missing { request, hashes: hashes.into_iter().filter(|hash| !self.held.contains_key(hash)).collect() }],
            BlobRequest::Put { hash, encoding, mut bytes } => {
                self.puts += 1;
                if flip {
                    let last = bytes.len() - 1;
                    bytes[last] ^= 1;
                }
                let encoding = if encoding == BlobEncoding::Raw { TileEncoding::Raw } else { TileEncoding::Deflate };
                match unwrap_blob(encoding, &bytes, &hash) {
                    Ok(raw) => {
                        self.held.insert(hash, raw);
                        vec![BlobReply::Ack { hash }]
                    }
                    Err(_) => vec![BlobReply::Refused { hash, code: "sync.blob-mismatch".into() }],
                }
            }
            BlobRequest::Get { hashes } => hashes
                .into_iter()
                .map(|hash| match self.held.get(&hash) {
                    Some(raw) => {
                        let (encoding, bytes) = wrap_blob(raw);
                        let encoding = if encoding == TileEncoding::Raw { BlobEncoding::Raw } else { BlobEncoding::Deflate };
                        BlobReply::Data { hash, encoding, bytes }
                    }
                    None => BlobReply::Absent { hash },
                })
                .collect(),
        }
    }
}

fn upload(upload: &mut BlobUpload, hub: &mut Hub, local: &Blobs, mut lose_after: Option<usize>, flip: Option<usize>) -> Result<(), BlobTransferFault> {
    loop {
        let frames = upload.advance(&mut |hash| local.get(hash).cloned())?;
        if frames.is_empty() && !upload.busy() {
            assert!(upload.complete(), "an idle upload is complete");
            return Ok(());
        }
        for frame in frames {
            let put = matches!(frame, BlobRequest::Put { .. });
            let replies = hub.handle(frame, put && flip == Some(hub.puts + 1));
            if put && lose_after == Some(hub.puts) {
                lose_after = None;
                upload.reconnect();
                break;
            }
            for reply in replies {
                upload.receive(&reply)?;
            }
        }
    }
}

#[test]
fn upload_brings_every_blob_of_an_image_to_the_hub_once() {
    let fixture = fixture();
    let (root, local) = image(&fixture);
    let cases = &fixture["upload"];
    assert_eq!(local.len() as u64, fixture["blobs"].as_u64().unwrap());
    for (lose_after, expected) in [(None, &cases["cold"]), (cases["resumed"]["connectionLostAfterPuts"].as_u64(), &cases["resumed"])] {
        let (mut transfer, mut hub) = (BlobUpload::default(), Hub::default());
        transfer.add([root]);
        upload(&mut transfer, &mut hub, &local, lose_after.map(|puts| puts as usize), None).unwrap();
        assert_eq!(hub.held, local);
        assert_eq!(hub.puts as u64, expected["puts"].as_u64().unwrap());
        assert_eq!(transfer.status(false).completed, local.len());
        assert_eq!(transfer.status(false).total, local.len());
        transfer.add([root]);
        assert!(transfer.complete(), "naming a held image again asks nothing");
    }
}

#[test]
fn a_blob_damaged_on_the_way_is_refused_and_sent_again() {
    let fixture = fixture();
    let (root, local) = image(&fixture);
    let expected = &fixture["upload"]["corrupted"];
    let (mut transfer, mut hub) = (BlobUpload::default(), Hub::default());
    transfer.add([root]);
    let fault = upload(&mut transfer, &mut hub, &local, None, expected["flippedPut"].as_u64().map(|put| put as usize)).unwrap_err();
    assert_eq!(fault.code(), expected["code"].as_str().unwrap());
    assert!(hub.held.iter().all(|(hash, bytes)| local.get(hash) == Some(bytes)));
    transfer.reconnect();
    upload(&mut transfer, &mut hub, &local, None, None).unwrap();
    assert_eq!(hub.held.len() as u64, expected["heldAfterRetry"].as_u64().unwrap());
}

#[test]
fn upload_sends_only_what_the_hub_lacks_and_reports_a_blob_this_device_lacks() {
    let fixture = fixture();
    let (root, mut local) = image(&fixture);
    let expected = &fixture["upload"]["partlyHeld"];
    let (mut transfer, mut hub) = (BlobUpload::default(), Hub::default());
    hub.held = local.iter().take(expected["heldBefore"].as_u64().unwrap() as usize).map(|(hash, bytes)| (*hash, bytes.clone())).collect();
    transfer.add([root]);
    upload(&mut transfer, &mut hub, &local, None, None).unwrap();
    assert_eq!(hub.puts as u64, expected["puts"].as_u64().unwrap());
    local.remove(&root.hash);
    let mut transfer = BlobUpload::default();
    transfer.add([root]);
    let fault = upload(&mut transfer, &mut hub, &local, None, None).unwrap_err();
    assert_eq!(fault.code(), fixture["upload"]["missingLocally"]["code"].as_str().unwrap());
}

fn download(fetch: &mut BlobFetch, hub: &mut Hub, local: &mut Blobs, mut lose_after: Option<usize>, flip: Option<usize>) -> Result<(), BlobTransferFault> {
    let mut replies_seen = 0;
    loop {
        let Some(request) = fetch.advance(&mut |hash| local.get(hash).cloned())? else {
            if fetch.busy() {
                continue;
            }
            assert!(fetch.complete(), "an idle fetch is complete");
            return Ok(());
        };
        for mut reply in hub.handle(request, false) {
            replies_seen += 1;
            if flip == Some(replies_seen) {
                if let BlobReply::Data { bytes, .. } = &mut reply {
                    let last = bytes.len() - 1;
                    bytes[last] ^= 1;
                }
            }
            fetch.receive(&reply, &mut |hash, bytes| {
                local.insert(*hash, bytes.to_vec());
            })?;
            if lose_after == Some(replies_seen) {
                lose_after = None;
                fetch.reconnect();
                break;
            }
        }
    }
}

#[test]
fn a_replica_fetches_the_blobs_it_lacks() {
    let fixture = fixture();
    let (root, blobs) = image(&fixture);
    let cases = &fixture["download"];
    for (lose_after, expected) in [(None, &cases["cold"]), (cases["resumed"]["connectionLostAfterReplies"].as_u64(), &cases["resumed"])] {
        let mut hub = Hub { held: blobs.clone(), puts: 0 };
        let (mut fetch, mut local) = (BlobFetch::default(), Blobs::new());
        fetch.add([root]);
        download(&mut fetch, &mut hub, &mut local, lose_after.map(|replies| replies as usize), None).unwrap();
        assert_eq!(local, blobs);
        assert_eq!(local.len() as u64, expected["fetched"].as_u64().unwrap());
    }
    let mut hub = Hub { held: blobs.clone(), puts: 0 };
    let (mut fetch, mut local) = (BlobFetch::default(), Blobs::new());
    fetch.add([root]);
    let fault = download(&mut fetch, &mut hub, &mut local, None, cases["corrupted"]["flippedReply"].as_u64().map(|reply| reply as usize)).unwrap_err();
    assert_eq!(fault.code(), cases["corrupted"]["code"].as_str().unwrap());
    assert!(local.iter().all(|(hash, bytes)| blobs.get(hash) == Some(bytes)));
}

#[test]
fn two_clients_of_one_hub_converge_on_an_image() {
    let (root, blobs) = image(&fixture());
    let (mut author, mut reader, mut hub, mut received) = (BlobUpload::default(), BlobFetch::default(), Hub::default(), Blobs::new());
    author.add([root]);
    upload(&mut author, &mut hub, &blobs, None, None).unwrap();
    reader.add([root]);
    download(&mut reader, &mut hub, &mut received, None, None).unwrap();
    assert_eq!(received, blobs);
}

#[semio_framework_async_macros::async_test]
async fn the_blob_frames_are_the_fixtures_wire_bytes_both_ways() {
    let fixture = fixture();
    let bytes = |text: &Value| -> Vec<u8> { text.as_str().unwrap().as_bytes().chunks(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect() };
    for row in fixture["frames"]["client"].as_array().unwrap() {
        let expected = bytes(&row["hex"]);
        let (lane, frame) = semio_os_spr::decode_client_frame(&expected).await.unwrap();
        assert!(matches!(frame, semio_os_spr::ClientFrame::Blob(_)));
        assert_eq!(semio_os_spr::encode_client_frame(&frame, lane).await, expected);
    }
    for row in fixture["frames"]["server"].as_array().unwrap() {
        let expected = bytes(&row["hex"]);
        let (lane, frame) = semio_os_spr::decode_server_frame(&expected).await.unwrap();
        assert!(matches!(frame, semio_os_spr::ServerFrame::Blob(_)));
        assert_eq!(semio_os_spr::encode_server_frame(&frame, lane).await, expected);
    }
}

fn referenced_images(fixture: &Value) -> Vec<ImageReference> {
    (0..fixture["images"].as_u64().unwrap())
        .map(|at| {
            let mut blobs = Blobs::new();
            let mut job = EncodeJob::new(1, 1).unwrap();
            job.step(&[at as u8, (at >> 8) as u8, 7, 255], &mut blobs, usize::MAX).unwrap();
            let image = job.result().unwrap();
            ImageReference { root: image.root, width: image.width, height: image.height }
        })
        .collect()
}

#[test]
fn thousands_of_images_are_named_by_several_lines_and_a_broken_one_names_none_silently() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🖼️references/🔣️.json")).expect("fixture");
    let mut references = referenced_images(&fixture);
    let lines = image_reference_lines(&references);
    assert_eq!(lines.len() as u64, fixture["lines"].as_u64().unwrap());
    let digest: String = semio_framework_hash::hash(lines.join("\n").as_bytes()).as_bytes().iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(digest, fixture["digest"].as_str().unwrap());
    references.sort_unstable();
    assert_eq!(parse_image_reference_lines(&lines), Ok(references));
    let named = parse_image_reference_lines(&[fixture["mixed"]["line"].as_str().unwrap().to_string()]).unwrap();
    let expected = fixture["mixed"]["images"].as_array().unwrap();
    assert_eq!(named.len(), expected.len());
    for (image, row) in named.iter().zip(expected) {
        assert_eq!(image.root.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), row["root"].as_str().unwrap());
        assert_eq!((u64::from(image.width), u64::from(image.height)), (row["width"].as_u64().unwrap(), row["height"].as_u64().unwrap()));
    }
    for row in fixture["broken"].as_array().unwrap() {
        let broken: Vec<String> = match row["lines"].as_array() {
            Some(lines) => lines.iter().map(|line| line.as_str().unwrap().to_string()).collect(),
            None => vec![lines.join(",")],
        };
        assert_eq!(parse_image_reference_lines(&broken).unwrap_err().code(), "blob.references-unreadable", "{}", row["name"]);
    }
}

#[test]
fn byte_tree_upload_waits_for_every_ack_and_rejects_bad_extent_or_hash() {
    use semio_framework_replication_mutation::{byte_link, ByteTreeWriter, BYTE_CHUNK_BYTES};
    let bytes = vec![37; BYTE_CHUNK_BYTES + 17];
    let mut blobs = Blobs::new();
    let mut writer = ByteTreeWriter::default();
    writer.push(&bytes, &mut |hash, bytes| { blobs.insert(hash, bytes); }).unwrap();
    let reference = writer.finish(&mut |hash, bytes| { blobs.insert(hash, bytes); }).unwrap();
    let root = byte_link(&reference).unwrap();
    let mut transfer = BlobUpload::default();
    transfer.add_bytes([root]);
    assert!(!transfer.complete());
    let first = transfer.advance(&mut |hash| blobs.get(hash).cloned()).unwrap();
    assert!(!transfer.complete());
    let mut hub = Hub::default();
    for frame in first { for reply in hub.handle(frame, false) { transfer.receive(&reply).unwrap(); } }
    assert!(!transfer.complete());
    upload(&mut transfer, &mut hub, &blobs, Some(1), None).unwrap();
    assert_eq!(hub.held, blobs);
    let mut broken = BlobUpload::default();
    broken.add_bytes([root]);
    let mut corrupt = blobs.clone();
    corrupt.get_mut(&root.hash).unwrap()[0] ^= 1;
    assert_eq!(broken.advance(&mut |hash| corrupt.get(hash).cloned()), Err(BlobTransferFault::Malformed(root.hash)));
    let mut wrong = reference;
    wrong.byte_size -= 1;
    let mut extent = BlobUpload::default();
    extent.add_bytes([byte_link(&wrong).unwrap()]);
    assert!(matches!(extent.advance(&mut |hash| blobs.get(hash).cloned()), Err(BlobTransferFault::Malformed(_))));
}

#[test]
fn a_replica_fetches_and_validates_a_complete_byte_tree_before_storing_each_blob() {
    use semio_framework_replication_mutation::{byte_link, ByteTreeWriter, BYTE_CHUNK_BYTES};
    let mut blobs = Blobs::new();
    let mut writer = ByteTreeWriter::default();
    writer.push(&vec![19; BYTE_CHUNK_BYTES + 17], &mut |hash, bytes| { blobs.insert(hash, bytes); }).unwrap();
    let reference = writer.finish(&mut |hash, bytes| { blobs.insert(hash, bytes); }).unwrap();
    let mut hub = Hub { held: blobs.clone(), puts: 0 };
    let (mut fetch, mut local) = (BlobFetch::default(), Blobs::new());
    fetch.add_stored([UploadLink::Bytes(byte_link(&reference).unwrap())]);
    download(&mut fetch, &mut hub, &mut local, Some(1), None).unwrap();
    assert_eq!(local, blobs);

    let bytes = vec![3; 17];
    let mut writer = ByteTreeWriter::default();
    writer.push(&bytes, &mut |_, _| {}).unwrap();
    let mut reference = writer.finish(&mut |_, _| {}).unwrap();
    reference.byte_size += 1;
    let mut fetch = BlobFetch::default();
    fetch.add_stored([UploadLink::Bytes(byte_link(&reference).unwrap())]);
    let request = fetch.advance(&mut |_| None).unwrap().unwrap();
    let mut hub = Hub::default();
    hub.held.insert(reference.root, bytes);
    let mut stored = false;
    for reply in hub.handle(request, false) {
        assert_eq!(fetch.receive(&reply, &mut |_, _| stored = true), Err(BlobTransferFault::Malformed(reference.root)));
    }
    assert!(!stored);
}
