//! 🧪️ The tile format fixture, resumption and cancellation, and the cost of one dab.
use super::*;
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::Instant;

type Blobs = BTreeMap<TileHash, Vec<u8>>;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn number(value: &Value) -> u32 {
    u32::try_from(value.as_u64().expect("number")).expect("u32")
}

fn color(value: &Value) -> [u8; 4] {
    std::array::from_fn(|channel| u8::try_from(value[channel].as_u64().expect("channel")).expect("byte"))
}

fn rect(value: &Value) -> Rect {
    Rect { x: number(&value["x"]), y: number(&value["y"]), width: number(&value["width"]), height: number(&value["height"]) }
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex")).collect()
}

fn noise(mut state: u32, length: usize) -> Vec<u8> {
    (0..length)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect()
}

fn samples(fill: &Value) -> Vec<u8> {
    let area = rect(fill);
    let pixels = (area.width * area.height) as usize;
    if fill["seed"].is_u64() {
        noise(number(&fill["seed"]), pixels * 4)
    } else {
        color(&fill["color"]).repeat(pixels)
    }
}

fn write(pixels: &mut [u8], width: u32, area: Rect, bytes: &[u8]) {
    let row = area.width as usize * 4;
    for y in 0..area.height {
        let to = ((area.y + y) * width + area.x) as usize * 4;
        pixels[to..to + row].copy_from_slice(&bytes[y as usize * row..][..row]);
    }
}

fn render(picture: &Value) -> Vec<u8> {
    let width = number(&picture["width"]);
    let mut pixels = color(&picture["background"]).repeat((width * number(&picture["height"])) as usize);
    for fill in picture["fills"].as_array().expect("fills") {
        write(&mut pixels, width, rect(fill), &samples(fill));
    }
    pixels
}

fn encode(pixels: &[u8], width: u32, height: u32, blobs: &mut Blobs, units: usize) -> TiledImageRef {
    let mut job = EncodeJob::new(width, height).expect("extent");
    while job.result().is_none() {
        job.step(pixels, blobs, units).expect("encode");
    }
    assert_eq!(job.progress().completed, job.progress().total);
    job.result().expect("done")
}

fn edit(base: TiledImageRef, area: Rect, bytes: &[u8], blobs: &mut Blobs, units: usize) -> TiledImageRef {
    let mut job = EditJob::new(base, area).expect("region");
    while job.result().is_none() {
        job.step(bytes, blobs, units).expect("edit");
    }
    assert_eq!(job.progress().completed, job.progress().total);
    job.result().expect("done")
}

fn read(base: TiledImageRef, area: Rect, blobs: &Blobs, units: usize) -> Result<Vec<u8>, TileError> {
    let mut job = ReadJob::new(base, area)?;
    let mut output = vec![0; (area.width * area.height) as usize * 4];
    while !job.progress().done {
        job.step(&mut output, blobs, units)?;
    }
    assert_eq!(job.progress().completed, job.progress().total);
    Ok(output)
}

#[test]
fn encodes_and_reads_the_fixture_images() {
    for picture in fixture()["images"].as_array().expect("images") {
        let (width, height, mut blobs) = (number(&picture["width"]), number(&picture["height"]), Blobs::new());
        let pixels = render(picture);
        let base = encode(&pixels, width, height, &mut blobs, 3);
        assert_eq!(base.root.to_vec(), hex(picture["root"].as_str().expect("root")), "{}", picture["name"]);
        assert_eq!(blobs.len() as u64, picture["blobs"].as_u64().expect("blobs"), "{}", picture["name"]);
        assert_eq!(blobs.values().map(Vec::len).sum::<usize>() as u64, picture["blobBytes"].as_u64().expect("bytes"), "{}", picture["name"]);
        assert!(blobs.values().all(|bytes| bytes.len() <= MAXIMUM_BLOB_BYTES));
        for (hash, bytes) in &blobs {
            let (encoding, stored) = wrap_blob(bytes);
            assert!(stored.len() <= bytes.len());
            assert_eq!(&unwrap_blob(encoding, &stored, hash).expect("unwrap"), bytes);
        }
        assert!(read(base, Rect { x: 0, y: 0, width, height }, &blobs, 5).expect("read") == pixels, "{}", picture["name"]);
    }
}

#[test]
fn random_edits_end_at_the_root_of_a_fresh_encoding() {
    let fixture = fixture();
    let edits = &fixture["edits"];
    let (width, height, mut blobs) = (number(&edits["width"]), number(&edits["height"]), Blobs::new());
    let mut pixels = render(edits);
    let mut base = encode(&pixels, width, height, &mut blobs, usize::MAX);
    for step in edits["steps"].as_array().expect("steps") {
        let (area, bytes) = (rect(step), samples(step));
        base = edit(base, area, &bytes, &mut blobs, 1);
        write(&mut pixels, width, area, &bytes);
        assert_eq!(base.root.to_vec(), hex(step["root"].as_str().expect("root")));
        assert_eq!(base, encode(&pixels, width, height, &mut Blobs::new(), usize::MAX));
        assert!(read(base, area, &blobs, usize::MAX).expect("read") == bytes);
    }
}

#[test]
fn a_step_that_lacks_a_blob_repeats_and_a_dropped_job_changes_nothing() {
    let fixture = fixture();
    let edits = &fixture["edits"];
    let mut blobs = Blobs::new();
    let pixels = render(edits);
    let base = encode(&pixels, number(&edits["width"]), number(&edits["height"]), &mut blobs, usize::MAX);
    let (area, bytes) = (Rect { x: 100, y: 100, width: 40, height: 40 }, noise(9, 40 * 40 * 4));
    let mut cancelled = EditJob::new(base, area).expect("region");
    cancelled.step(&bytes, &mut blobs.clone(), 3).expect("step");
    assert!(cancelled.result().is_none());
    drop(cancelled);
    let complete = edit(base, area, &bytes, &mut blobs.clone(), usize::MAX);
    let (mut held, mut fetched) = (Blobs::new(), 0);
    let mut job = EditJob::new(base, area).expect("region");
    while job.result().is_none() {
        match job.step(&bytes, &mut held, 1) {
            Ok(_) => {}
            Err(TileError::MissingBlob(hash)) => {
                held.insert(hash, blobs[&hash].clone());
                fetched += 1;
            }
            Err(error) => panic!("{error:?}"),
        }
    }
    assert!(fetched > 1);
    assert_eq!(job.result(), Some(complete));
}

#[test]
fn unwraps_a_foreign_deflate_stream_and_refuses_wrong_bytes() {
    let fixture = fixture();
    let deflated = &fixture["deflated"];
    let mut tile = color(&deflated["background"]).repeat(128 * 128);
    write(&mut tile, 128, rect(&deflated["fill"]), &samples(&deflated["fill"]));
    let hash: TileHash = hex(deflated["hash"].as_str().expect("hash")).try_into().expect("32 bytes");
    let stored = hex(deflated["stored"].as_str().expect("stored"));
    assert!(unwrap_blob(TileEncoding::Deflate, &stored, &hash).expect("deflate") == tile);
    assert_eq!(wrap_blob(&tile).0, TileEncoding::Deflate);
    let full = noise(2, MAXIMUM_BLOB_BYTES);
    assert_eq!(wrap_blob(&full), (TileEncoding::Raw, full.clone()));
    assert_eq!(unwrap_blob(TileEncoding::Raw, &tile[4..], &hash), Err(TileError::CorruptBlob(hash)));
    assert_eq!(unwrap_blob(TileEncoding::Raw, &vec![0; MAXIMUM_BLOB_BYTES + 1], &hash), Err(TileError::CorruptBlob(hash)));
}

#[test]
fn refuses_a_tree_that_is_not_canonical_and_requests_outside_the_image() {
    let mut blobs = Blobs::new();
    let grid = tree::Grid::new(8, 8).expect("grid");
    let node = tree::file(&mut blobs, b"SMTN\x01\x00".to_vec());
    let base = TiledImageRef { width: 8, height: 8, root: tree::file_root(&mut blobs, grid, &[Entry::Blob(node)]) };
    assert_eq!(read(base, Rect { x: 0, y: 0, width: 8, height: 8 }, &blobs, 1), Err(TileError::Malformed(node)));
    assert_eq!(ReadJob::new(base, Rect { x: 1, y: 0, width: 8, height: 8 }).err(), Some(TileError::Region));
    assert_eq!(EncodeJob::new(16_385, 1).err(), Some(TileError::Extent));
    assert_eq!(EncodeJob::new(16_384, 16_384).err(), Some(TileError::Extent));
}

#[test]
fn times_one_dab_in_a_4000_by_4000_image() {
    let (side, mut blobs) = (4000_u32, Blobs::new());
    let pixels = noise(11, (side * side) as usize * 4);
    let started = Instant::now();
    let mut base = encode(&pixels, side, side, &mut blobs, usize::MAX);
    let encoded = started.elapsed();
    let bytes = [255_u8, 0, 0, 255].repeat(24 * 24);
    let dabs = 20_u32;
    let started = Instant::now();
    for dab in 0..dabs {
        let before = blobs.len();
        let (x, y) = (128 * (dab + 2) - 12, 128 * (dab + 3) - 12);
        base = edit(base, Rect { x, y, width: 24, height: 24 }, &bytes, &mut blobs, 1);
        let touched = |side: u32| (((x + 23) / side - x / side + 1) * ((y + 23) / side - y / side + 1)) as usize;
        assert!(blobs.len() - before <= touched(128) + touched(2048) + 1);
    }
    println!("TIMING tiles 4000x4000 encode={encoded:?} dab_mean={:?}", started.elapsed() / dabs);
}
