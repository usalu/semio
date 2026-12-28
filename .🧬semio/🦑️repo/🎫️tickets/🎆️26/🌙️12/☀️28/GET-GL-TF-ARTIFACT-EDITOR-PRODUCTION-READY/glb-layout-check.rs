const GLB_MAGIC: &[u8; 4] = b"glTF";
const GLB_VERSION: u32 = 2;
const CHUNK_TYPE_BIN: &[u8; 4] = b"BIN\0";
const CHUNK_TYPE_JSON: &[u8; 4] = b"JSON";

#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/📏️glb-layout/🦀️.rs"]
mod glb_layout;

#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📤️export/🧊️glb/🦀️.rs"]
mod glb_writer;

#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📤️export/🧵️glb-pages/🦀️.rs"]
mod glb_pages;

use glb_layout::{GlbChunkCursor, GlbChunkError, GlbChunkRanges, GlbLayoutCursor};
use std::env;
use std::fs;

fn describe(decoded: Result<GlbChunkRanges, GlbChunkError>) -> String {
    match decoded {
        Ok(chunks) => {
            let bin = chunks.bin.map_or(String::from("-"), |range| format!("{}:{}", range.start, range.end));
            format!("{}:{},{}", chunks.json.start, chunks.json.end, bin)
        }
        Err(error) => format!("{error:?}"),
    }
}

fn main() {
    let mut args = env::args().skip(1).peekable();
    if args.peek().is_some_and(|argument| argument == "--exports") {
        args.next();
        let mut cases = 0;
        while let Some(prefix) = args.next() {
            let has_bin = args.next().unwrap() == "1";
            let expected = fs::read(format!("{prefix}.glb")).unwrap();
            let mut json = fs::read(format!("{prefix}.json")).unwrap();
            let bin = has_bin.then(|| fs::read(format!("{prefix}.bin")).unwrap());
            assert_eq!(glb_writer::pack_glb_bytes(json.clone(), bin.as_deref()).unwrap(), expected);
            json.try_reserve_exact(expected.len() - json.len()).unwrap();
            let original = json.as_ptr();
            let packed = glb_writer::pack_glb_bytes(json, bin.as_deref()).unwrap();
            assert_eq!(packed.as_ptr(), original);
            assert_eq!(packed, expected);
            let json = fs::read(format!("{prefix}.json")).unwrap();
            let original_bin = bin.as_deref();
            for page_size in [1, 2, 3, 7, 64] {
                for budget in [2, usize::MAX] {
                    let mut cursor = glb_pages::GlbPages::new(&json, original_bin).unwrap();
                    assert_eq!(cursor.total(), expected.len());
                    let mut rendered = Vec::new();
                    let mut page = vec![0; page_size];
                    assert_eq!(cursor.advance(&json.clone(), original_bin, &mut page, budget), Err(glb_pages::GlbPageError::SourceChanged));
                    assert_eq!(cursor.advance(&json, original_bin, &mut page, 0).unwrap(), 0);
                    let mut turns = 0;
                    while !cursor.finished() {
                        turns += 1;
                        assert!(turns <= expected.len() + 1);
                        let count = cursor.advance(&json, original_bin, &mut page, budget).unwrap();
                        assert!(count <= budget);
                        rendered.extend_from_slice(&page[..count]);
                    }
                    assert_eq!(rendered, expected);
                }
            }
            for input_width in [1, 3, 7, 64] {
                for output_width in [1, 3, 7, 64] {
                    let mut stream = glb_pages::GlbStream::new(json.len(), original_bin).unwrap();
                    let mut output = Vec::new();
                    let mut page = vec![0; output_width];
                    let mut source_position = 0;
                    let mut page_end = 0;
                    assert_eq!(stream.total(), expected.len());
                    while !stream.finished() {
                        if source_position == page_end {
                            page_end = (page_end + input_width).min(json.len());
                        }
                        let eof = source_position == json.len();
                        let source_page = &json[source_position..page_end];
                        let step = stream.advance(source_page, eof, original_bin, &mut page, output_width).unwrap();
                        assert!(step.json_consumed <= source_page.len());
                        assert!(step.work > 0 || stream.finished());
                        assert!(step.written <= step.work && step.work <= output_width);
                        source_position += step.json_consumed;
                        output.extend_from_slice(&page[..step.written]);
                    }
                    assert_eq!(source_position, json.len());
                    assert_eq!(output, expected);
                }
            }
            cases += 1;
        }
        assert!(cases > 0);
        let mut stream = glb_pages::GlbStream::new(4, None).unwrap();
        let mut untouched = [99; 8];
        for (page, eof) in [(&b"{}"[..], true), (&b"[0,1]"[..], false)] {
            assert_eq!(stream.advance(page, eof, None, &mut untouched, 8), Err(glb_pages::GlbPageError::JsonLength));
            assert_eq!(untouched, [99; 8]);
        }
        println!("Actual Rust GLB writer matched {cases} canonical exports and agreed with bounded slice and streaming framing");
        return;
    }
    let mut cases = 0;
    while let Some(path) = args.next() {
        let bytes = fs::read(&path).unwrap();
        let wanted = args.next().unwrap();
        let contiguous = (|| {
            let mut cursor = GlbChunkCursor::start(&bytes)?;
            assert_eq!(cursor.advance(&bytes.clone()), Err(GlbChunkError::SourceChanged));
            while !cursor.advance(&bytes)? {}
            cursor.finish()
        })();
        assert_eq!(describe(contiguous), wanted, "contiguous {}", path);
        for width in [1, 3, 7, 9, 16] {
            let pages = bytes.chunks(width).collect::<Vec<_>>();
            let mut read_bytes = 0;
            let mut read = |offset: usize| {
                read_bytes += 1;
                pages[offset / width][offset % width]
            };
            let decoded = (|| {
                let mut scan = GlbLayoutCursor::start(std::array::from_fn(|index| read(index)), bytes.len())?;
                while let Some(range) = scan.next_header()? {
                    let header = std::array::from_fn(|index| read(range.start + index));
                    assert_eq!(scan.accept_header(range.start + 1, header), Err(GlbChunkError::SourceChanged));
                    scan.accept_header(range.start, header)?;
                }
                scan.finish()
            })();
            assert_eq!(describe(decoded), wanted, "fragmented {}", path);
            assert!(read_bytes < bytes.len());
        }
        cases += 1;
    }
    assert!(cases > 0);
    println!("Actual Rust GLB scanner matched {cases} cases across five fragmented widths");
}
