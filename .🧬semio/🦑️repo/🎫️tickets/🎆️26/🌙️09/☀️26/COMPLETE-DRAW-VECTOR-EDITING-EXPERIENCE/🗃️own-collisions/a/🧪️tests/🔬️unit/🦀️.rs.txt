//! 🧪️ The sharp-verified shared files and code streams are reproduced byte for byte and decode to the indexed colours through the owned GIF decoder.
use super::*;
use semio_framework_value_testing_allocator as _;
use semio_framework_pixels_gif::{GifDecodeInput, GifDecodeJob};
use semio_framework_value::{retained_clone::AuthoringWallet, RetainedCloneGrant};

fn image(row: &serde_json::Value) -> GifIndexedImage {
    let number = |key: &str| row[key].as_u64().unwrap() as usize;
    let (width, height, entries) = (number("width"), number("height"), number("entries"));
    let rule = row["rule"].as_str().unwrap();
    let mut state = 0x9e37_79b9_u32;
    let indices: Vec<u8> = (0..width * height)
        .map(|at| match rule {
            "noise" => {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                (state as usize % entries) as u8
            }
            "solid" => 0,
            _ => ((at + at / width) % entries) as u8,
        })
        .collect();
    let byte = |at: usize| ((at * 37 + 11) % 256) as u8;
    let palette = (0..entries).map(|entry| [byte(entry * 3), byte(entry * 3 + 1), byte(entry * 3 + 2)]).collect();
    GifIndexedImage { width: width as u32, height: height as u32, palette, indices: Pages::from(indices.as_slice()), transparent_index: row["transparentIndex"].as_u64().map(|index| index as u8), exact: true }
}

fn decode(file: Vec<u8>) -> Vec<u8> {
    let grant = RetainedCloneGrant { maximum_items: 1 << 16, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 1, ..Default::default() };
    let mut wallet = AuthoringWallet::self_funded();
    let mut job = GifDecodeJob::new(GifDecodeInput { data: file, max_pixels: 1 << 20, max_bytes: 1 << 22, max_chunks: 1 << 16 }).ok().unwrap();
    while !job.progress().done {
        wallet.run(grant, 1 << 32, |effect| job.advance(effect)).unwrap().unwrap().output.unwrap();
    }
    job.result().unwrap().pixels.clone()
}

/// 🚚️ Advances in `quantum` steps and collects every page as soon as it leaves.
fn written(mut job: GifEncodeJob, quantum: usize) -> Vec<Vec<u8>> {
    let mut pages = Vec::new();
    loop {
        let done = job.advance(quantum).unwrap().done;
        pages.extend(std::iter::from_fn(|| job.take_page()));
        if done {
            return pages;
        }
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    u64::from(bytes.iter().fold(2_166_136_261_u32, |hash, &byte| (hash ^ u32::from(byte)).wrapping_mul(16_777_619)))
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn shared_files_are_reproduced_in_any_quantum_and_decode() {
    for row in fixture()["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let source = image(row);
        let expected: Vec<u8> = source.indices.to_vec().iter().flat_map(|&index| if Some(index) == source.transparent_index { [0; 4] } else { let [r, g, b] = source.palette[usize::from(index)]; [r, g, b, 255] }).collect();
        let file = written(GifEncodeJob::new(source).unwrap(), 3).concat();
        assert_eq!(file.iter().map(|byte| format!("{byte:02x}")).collect::<String>(), row["hex"].as_str().unwrap(), "{name}");
        assert_eq!(decode(file), expected, "{name}");
    }
}

#[test]
fn indices_across_a_sample_page_never_release_more_than_one_mebibyte() {
    for row in fixture()["pages"].as_array().unwrap() {
        let job = GifEncodeJob::new(image(row)).unwrap();
        let (pages, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| written(job, usize::MAX));
        assert!(heap.largest_release_bytes <= PAGE_BYTES, "{}", heap.largest_release_bytes);
        let file = pages.concat();
        assert_eq!((file.len() as u64, fnv1a(&file)), (row["bytes"].as_u64().unwrap(), row["fnv1a"].as_u64().unwrap()));
    }
}

#[test]
fn code_streams_cover_every_code_size_full_table_and_last_growth() {
    for row in fixture()["lzw"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let (length, minimum) = (row["length"].as_u64().unwrap() as usize, row["minimumCodeSize"].as_u64().unwrap() as u8);
        let mut state = 0x9e37_79b9_u32;
        let indices: Vec<u8> = (0..length)
            .map(|at| match row["rule"].as_str().unwrap() {
                "noise" => {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    (state % (1 << minimum)) as u8
                }
                "solid" => 0,
                _ => (at % 2) as u8,
            })
            .collect();
        let stream = lzw_encode(&indices, minimum);
        let hash = stream.iter().fold(2_166_136_261_u32, |hash, &byte| (hash ^ u32::from(byte)).wrapping_mul(16_777_619));
        assert_eq!((stream.len() as u64, u64::from(hash)), (row["bytes"].as_u64().unwrap(), row["fnv1a"].as_u64().unwrap()), "{name}");
        let mut chunks = Vec::new();
        let mut lzw = GifLzwEncoder::new(minimum);
        indices.chunks(97).for_each(|chunk| lzw.feed(chunk, &mut |byte| chunks.push(byte)));
        lzw.finish(&mut |byte| chunks.push(byte));
        assert_eq!(chunks, stream, "{name}");
        if length == 0 {
            continue;
        }
        let palette: Vec<[u8; 3]> = (0..1_usize << minimum).map(|entry| std::array::from_fn(|channel| (((entry * 3 + channel) * 37 + 11) % 256) as u8)).collect();
        let expected: Vec<u8> = indices.iter().flat_map(|&index| { let [r, g, b] = palette[usize::from(index)]; [r, g, b, 255] }).collect();
        let file = written(GifEncodeJob::new(GifIndexedImage { width: length as u32, height: 1, palette, indices: Pages::from(indices.as_slice()), transparent_index: None, exact: true }).unwrap(), usize::MAX).concat();
        assert_eq!(decode(file), expected, "{name}");
    }
}

#[test]
fn cancel_and_refusals() {
    let fixture = fixture();
    let row = &fixture["cases"][1];
    let mut job = GifEncodeJob::new(image(row)).unwrap();
    job.advance(3).unwrap();
    job.cancel();
    while !job.released() {
        job.advance(usize::MAX).unwrap();
    }
    assert!(!job.advance(usize::MAX).unwrap().done);
    assert_eq!(job.take_page(), None);
    let refused = |change: fn(&mut GifIndexedImage)| {
        let mut source = image(row);
        change(&mut source);
        GifEncodeJob::new(source).and_then(|mut job| job.advance(usize::MAX).map(|_| ())).unwrap_err()
    };
    assert_eq!(refused(|source| source.width = 0), GifEncodeRefusal::Extent);
    assert_eq!(refused(|source| source.indices = Pages::from([0].as_slice())), GifEncodeRefusal::IndexLength);
    assert_eq!(refused(|source| source.palette.clear()), GifEncodeRefusal::Palette);
    assert_eq!(refused(|source| source.indices = Pages::from([200; 35].as_slice())), GifEncodeRefusal::Index);
}

#[test]
fn no_buffer_above_one_mebibyte() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    assert_eq!(GIF_WRITE_BUFFERS.len(), fixture["buffers"].as_object().unwrap().len());
    for (name, bytes) in GIF_WRITE_BUFFERS {
        assert_eq!(fixture["buffers"][name].as_u64(), Some(bytes as u64), "{name}");
        assert!(bytes <= 1 << 20, "{name}");
    }
}
