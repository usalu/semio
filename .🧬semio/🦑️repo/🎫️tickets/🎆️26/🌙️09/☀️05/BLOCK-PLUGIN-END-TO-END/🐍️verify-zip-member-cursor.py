"""🧪️ Verify the original ZIP scanner and DEFLATE codec using Python's zipfile."""

import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import warnings
import zipfile

root = Path.cwd()
archive_codec = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/🚪️io/🔍️inspect-decode-and-sniff/🦀️.rs"
zip_root = archive_codec.parent.parent
deflate_codec = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🚪️io/🧮️zlib/🔓️inflate-and-zlib-frame/🦀️.rs"
law = json.loads((root / "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🗜️document-zip.json").read_text())
fixture = law["expandedBudget"]

macros = """
extern crate proc_macro;
use proc_macro::TokenStream;
#[proc_macro_derive(ToValue, attributes(value))] pub fn a(_:TokenStream)->TokenStream{TokenStream::new()}
#[proc_macro_derive(FromValue, attributes(value))] pub fn b(_:TokenStream)->TokenStream{TokenStream::new()}
#[proc_macro_derive(RetireOwned)] pub fn c(_:TokenStream)->TokenStream{TokenStream::new()}
#[proc_macro_derive(CanonicalJsonTree, attributes(canonical_json))] pub fn d(_:TokenStream)->TokenStream{TokenStream::new()}
#[proc_macro_derive(DslRecord, attributes(dsl))] pub fn e(_:TokenStream)->TokenStream{TokenStream::new()}
#[proc_macro_derive(RetainedClone)] pub fn f(_:TokenStream)->TokenStream{TokenStream::new()}
#[proc_macro_derive(ArtifactSchema, attributes(artifact_schema,state))] pub fn g(_:TokenStream)->TokenStream{TokenStream::new()}
"""
source = """
#![allow(dead_code, unused_imports)]
extern crate self as semio_framework_value;
extern crate self as semio_framework_pack_json;
extern crate self as semio_s_artifact_stdio_deflate;
extern crate self as pack;
pub use value_derive::{RetireOwned, CanonicalJsonTree};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueRefusalKind { UnsupportedOwner, InvalidValue, AllocationFailed, InvariantViolated, OwnershipLimit }
#[derive(Clone, Copy, Default)]
pub struct RetirementDemand { pub release_bytes: usize, pub depth: usize, pub copy_bytes: usize, pub capacity_bytes: usize }
#[derive(Debug)]
pub struct ValueError;
impl ValueError {
    pub fn new(_:ValueRefusalKind,_:String)->Self { Self }
    pub fn invariant(_: &'static str)->Self { Self }
}
#[derive(Debug, Default)]
pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize, pub retained_capacity_bytes: usize }
pub struct RetainedWorkOutcome<T, E> { pub result: Result<T,E>, pub work: u64 }
pub struct RetainedAllocationEffect<'a>(std::marker::PhantomData<&'a mut ()>);
pub struct RetainedGrant { pub maximum_items: usize, pub maximum_capacity_bytes: usize }
impl RetainedAllocationEffect<'_> {
    pub fn performed_boundary(&self) -> u64 { unreachable!("cold ZIP witness cannot allocate a retained history") }
    pub fn performed_since(&self, _: u64) -> Option<u64> { unreachable!("cold ZIP witness cannot allocate a retained history") }
    pub fn grant(&self) -> RetainedGrant { unreachable!("cold ZIP witness cannot allocate a retained history") }
    pub fn funds(&self, _: RetirementDemand, _: u64) -> Result<bool, ValueError> { unreachable!("cold ZIP witness cannot allocate a retained history") }
    pub fn actual(&mut self) -> &mut Option<usize> { unreachable!("cold ZIP witness cannot allocate a retained history") }
    pub fn performed(&mut self, _: u64) -> Result<bool, ValueError> { unreachable!("cold ZIP witness cannot allocate a retained history") }
}
pub trait ToValue {}
pub fn to_json_string<V:ToValue>(_:&V)->String { unreachable!() }
pub mod snapshot {
    pub trait ArtifactDsl: Sized {
        const EXTENSION:&'static str;
        fn print_dsl(&self)->String;
        fn parse_dsl(text:&str)->Result<Self,String>;
    }
}
const STDIO_ZIP_DOCUMENT_SCHEMA:&str="s.stdio.zip";
pub mod standards { pub mod v_rfc1950 { pub mod subsets { pub mod any { pub mod io {
    pub use crate::raw::inflate_raw_checked;
    pub fn deflate_raw_deterministic(_: &[u8])->Result<Vec<u8>,String>{unreachable!()}
    pub use deflate_raw_deterministic as deflate_raw_deterministic_high_search;
    pub use deflate_raw_deterministic as deflate_raw_deterministic_compact_high_search;
} } } } }
struct TunedDeflateEncodeJob;
impl TunedDeflateEncodeJob {
    fn level_nine(_:Vec<u8>)->Self { unreachable!() }
    fn illustrator(_:Vec<u8>)->Self { unreachable!() }
    fn finish(self)->Vec<u8> { unreachable!() }
}
fn deflate_raw(_: &[u8])->Vec<u8>{unreachable!()}
"""
modules = (
    ("bit_io", deflate_codec.parent.parent / "🔢️adler-bit-io-and-huffman/🦀️.rs"),
    ("lz77", deflate_codec.parent.parent / "🔎️lz77-matching/🦀️.rs"),
    ("raw", deflate_codec),
    ("model", zip_root.parent / "🧬️schema/📸️snapshot/🦀️.rs"),
    ("byte_primitives", zip_root / "🧮️byte-primitives-and-text/🦀️.rs"),
    ("encode", zip_root / "📮️encode/🦀️.rs"),
    ("inspect", archive_codec),
)
for name, path in modules:
    source += f'#[path = "{path}"] mod {name};\nuse {name}::*;\n'
retained = root / "🧰️framework/🔨️modules/🗜️deflate"
source += "mod retained_deflate {\nuse super::ValueRefusalKind;\n"
for name, path in (
    ("errors_and_tables", "📋️errors-and-tables/🦀️.rs"),
    ("bit_io_and_huffman", "🔁️bit-io-and-huffman/🦀️.rs"),
    ("inflate_state", "🧱️inflate-state/🦀️.rs"),
    ("inflater", "🚰️inflater/🦀️.rs"),
    ("inflate_run", "🚰️inflater/🏃️run/🦀️.rs"),
    ("checksum", "☑️checksum/🦀️.rs"),
):
    source += f'#[path = "{retained / path}"] pub mod {name};\n'
    if name != "checksum":
        source += f'pub use {name}::*;\n'
source += """
}
pub use retained_deflate::{checksum, InflateRunBudget, Inflater, RetainedInflateCloseStep, RetainedInflateAllocationStep, RetainedInflateAllocationError, RetainedInflateFundedError, RETAINED_INFLATE_WINDOW_BYTES};
mod decoder_shell {
    use crate::retained_deflate::DeflateError;
    const METHOD_STORED: u16 = 0;
    const METHOD_DEFLATED: u16 = 8;
    pub struct ZipArchive<'a>(&'a [u8]);
    pub struct ZipEntryHeader { method: u16, raw_len: u32, crc: u32, name: String }
    pub enum ZipArchiveError {
        TooLarge(String), Truncated(&'static str), UnsupportedMethod(u16), Inflate(String, DeflateError),
    }
    impl ZipArchive<'_> {
        fn data_range(&self, _: &ZipEntryHeader) -> Result<std::ops::Range<usize>, ZipArchiveError> {
            Ok(0..self.0.len())
        }
    }
"""
source += f'#[path = "{retained / "🎒️zip/🚰️entry/🦀️.rs"}"] pub mod entry;\n'
source += """
}
pub mod archive_member {
    pub use crate::{InflateRunBudget, RetainedInflateCloseStep};
    pub use crate::decoder_shell::entry::ZipEntryDecoder;
}
fn main() {
    let mut args = std::env::args_os().skip(1);
    let data = std::fs::read(args.next().unwrap()).unwrap();
    let selected = args.next().unwrap().into_string().unwrap();
    if args.next().is_some() {
        assert!(decode_zip_selected_checked(&data, usize::MAX, usize::MAX, &|name| name == selected, &mut |_| true).is_err());
        assert!(expand_zip_selected(&data, usize::MAX, usize::MAX, &|name| name == selected, &mut |_| true).is_err());
        return;
    }
    let mut locator = ZipDirectoryLocator::new(data.len()).unwrap();
    loop {
        let (used, done) = locator.advance(&data, 3).unwrap();
        assert!(used <= 3);
        if done { break; }
        assert!(used > 0);
    }
    let directory = locator.directory(&data).unwrap().unwrap();
    let expected = decode_zip_bounded(&data, directory.count, usize::MAX).unwrap();
    let total = expected.entries.iter().map(|entry| entry.data.len()).sum::<usize>();
    let picked = decode_zip_selected_checked(&data, directory.count, total, &|name| name == selected, &mut |_| true).unwrap();
    assert_eq!(picked.entries, expected.entries.iter().filter(|entry| entry.name == selected).cloned().collect::<Vec<_>>());
    let count = directory.count;
    let mut last = ZipDecodeProgress::default();
    let staged = expand_zip_selected(&data, count, total, &|name| name == selected, &mut |progress| {
        assert!(progress.expanded_bytes >= last.expanded_bytes);
        assert!(progress.completed_entries >= last.completed_entries);
        last = progress;
        true
    }).unwrap();
    assert_eq!(staged, picked);
    assert_eq!(last.expanded_bytes, total);
    assert_eq!(last.completed_entries, count);
    if total > 0 {
        assert!(expand_zip_selected(&data, count, total, &|_| true, &mut |progress| progress.expanded_bytes == 0).is_err());
        let mut partial = ZipExpansion::new(data.len(), count, total).unwrap();
        while partial.progress().expanded_bytes == 0 {
            let grant = ZipExpansionGrant { work: 7, copy_bytes: 4096, capacity_bytes: partial.next_capacity(), release_bytes: partial.next_release() };
            assert_ne!(partial.advance(&data, grant, &|_| true, &mut || true).unwrap(), ZipExpansionReceipt::default());
        }
        assert!(partial.snapshot().is_none());
        for _ in 0..8 {
            if partial.decoder_is_retired() { break; }
            let release = partial.next_release();
            if release > 0 {
                assert_eq!(partial.close_member_step(release - 1), ZipExpansionReceipt::default());
            }
            assert!(partial.close_member_step(release).released_bytes <= release);
        }
        assert!(partial.decoder_is_retired());
        let (_, active, _, _, ready) = partial.into_storage();
        assert!(active.is_some_and(|entry| !entry.data.is_empty()));
        assert!(ready.is_none());
    }
    let mut work = ZipExpansion::new(data.len(), count, total).unwrap();
    let mut turns = 0;
    loop {
        turns += 1;
        assert!(turns < 500_000);
        let capacity = work.next_capacity();
        let release = work.next_release();
        if capacity > 0 {
            let denied = ZipExpansionGrant { work: 7, copy_bytes: 4096, capacity_bytes: capacity - 1, release_bytes: release };
            assert_eq!(work.advance(&data, denied, &|name| name == selected, &mut || true).unwrap(), ZipExpansionReceipt::default());
        }
        let grant = ZipExpansionGrant { work: 7, copy_bytes: 4096, capacity_bytes: capacity, release_bytes: release };
        assert_eq!(work.advance(&data, grant, &|name| name == selected, &mut || false).unwrap(), ZipExpansionReceipt::default());
        let delta = work.advance(&data, grant, &|name| name == selected, &mut || true).unwrap();
        assert_ne!(delta, ZipExpansionReceipt::default());
        assert!(delta.work <= grant.work && delta.copied_bytes <= grant.copy_bytes);
        assert!(delta.allocated_bytes <= capacity && delta.released_bytes <= release);
        if delta.complete { break; }
        assert!(work.take_snapshot().is_none());
    }
    assert!(work.decoder_is_retired());
    assert_eq!(work.take_snapshot().unwrap(), picked);
    let original_count = directory.count;
    let mut members = ZipMemberCursor::new(directory.clone(), data.len(), directory.count, total).unwrap();
    assert_eq!(members.entry_count(), expected.entries.len());
    assert!(members.next_entry(&data[..data.len() - 1]).is_err());
    let mut expanded = vec![];
    while let Some(plan) = members.next_entry(&data).unwrap() {
        let bytes = &data[plan.payload.clone()];
        let content = if plan.deflated { crate::raw::inflate_raw_bounded(bytes, plan.uncompressed_size).unwrap() } else { bytes.to_vec() };
        println!("{}\\t{}", plan.name, String::from_utf8_lossy(&content));
        let crc = crc32(&content);
        expanded.push(plan.finish(content, crc).unwrap());
    }
    assert_eq!(members.finish(expanded).unwrap(), expected);
    if original_count > 0 {
        assert!(ZipMemberCursor::new(directory.clone(), data.len(), original_count - 1, total).is_err());
        assert!(ZipMemberCursor::new(directory.clone(), data.len(), original_count, total).unwrap().finish(vec![]).is_err());
    }
    if total > 0 {
        assert!(decode_zip_bounded(&data, original_count, total - 1).is_err());
        assert!(decode_zip_selected_checked(&data, original_count, total - 1, &|_| false, &mut |_| true).is_err());
        let mut budget = ZipMemberCursor::new(directory, data.len(), original_count, total - 1).unwrap();
        while matches!(budget.next_entry(&data), Ok(Some(_))) {}
        assert!(budget.next_entry(&data).is_err());
    }
}
"""
class StreamingFile(io.BytesIO):
    """🧾️ Forces the ZIP oracle to write data descriptors."""
    def seekable(self):
        return False

    def seek(self, offset, whence=io.SEEK_SET):
        raise io.UnsupportedOperation("streamed ZIP")


generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
windows = sys.platform == "win32"
extension = ".dll" if windows else ".dylib" if sys.platform == "darwin" else ".so"
prefix = "" if windows else "lib"
with tempfile.TemporaryDirectory(dir=generated) as output:
    directory = Path(output)
    shim = directory / f"{prefix}zip_derives{extension}"
    binary = directory / ("cursor.exe" if windows else "cursor")
    (directory / "macros.rs").write_text(macros)
    (directory / "cursor.rs").write_text(source)
    rustc = ["rustc", "--edition=2024"]
    subprocess.run([*rustc, "--crate-name", "zip_derives", "--crate-type=proc-macro", str(directory / "macros.rs"), "-o", str(shim)], check=True)
    deps = [argument for alias in ("value_derive", "framework_schema", "semio_framework_dsl_record_derive") for argument in ("--extern", f"{alias}={shim}")]
    subprocess.run([*rustc, *deps, str(directory / "cursor.rs"), "-o", str(binary)], check=True)
    for mode in ("mixed", "descriptor", "zip64-local", "large-deflate", "empty-deflate-member", "unicode-metadata", "empty"):
        target = directory / f"{mode}.zip"
        stream = StreamingFile() if mode == "descriptor" else target
        with zipfile.ZipFile(stream, "w") as archive:
            archive.comment = b"comment slows the end-record search"
            if mode == "empty-deflate-member":
                archive.writestr(fixture["selected"], b"", compress_type=zipfile.ZIP_DEFLATED)
            elif mode == "unicode-metadata":
                archive.comment = bytes([0x80]) * 60_000
                info = zipfile.ZipInfo("αrchive.txt")
                info.comment = "Fünf Äste".encode()
                info.extra = b"\xfe\xca\x00\xe0" + b"x" * 57_344
                archive.writestr(info, "An independent Unicode member")
            elif mode == "large-deflate":
                large = next(row for row in law["inflate"] if row["id"] == "cancellable")
                archive.writestr(fixture["selected"], large["text"] * large["repeat"], compress_type=zipfile.ZIP_DEFLATED)
            elif mode != "empty":
                for index, (member, content) in enumerate(fixture["members"]):
                    if mode == "zip64-local":
                        with archive.open(member, "w", force_zip64=True) as entry:
                            entry.write(content.encode())
                    else:
                        archive.writestr(member, content, compress_type=zipfile.ZIP_STORED if index == 0 else zipfile.ZIP_DEFLATED)
        if mode == "descriptor":
            target.write_bytes(stream.getvalue())
        with zipfile.ZipFile(target) as reference:
            expected = "".join(f"{info.filename}\t{reference.read(info).decode()}\n" for info in reference.infolist())
            if mode == "large-deflate":
                assert reference.infolist()[0].file_size > 128 * 1024
            elif mode == "empty-deflate-member":
                assert reference.infolist()[0].file_size == 0
            elif mode == "unicode-metadata":
                assert len(reference.comment) == 60_000
                assert len(reference.infolist()[0].extra) > 50_000
            elif mode != "empty":
                assert len(reference.infolist()) == fixture["entryCount"]
                assert sum(info.file_size for info in reference.infolist()) == fixture["expandedBytes"]
        actual = subprocess.check_output([str(binary), str(target), fixture["selected"]], text=True)
        assert actual == expected, mode
        print(f"{mode}: real cursor and ZIP oracle agree")
        if mode == "mixed":
            with zipfile.ZipFile(target) as reference:
                omitted, selected = reference.infolist()
            corrupt = bytearray(target.read_bytes())
            with io.BytesIO(corrupt[omitted.header_offset + 26:omitted.header_offset + 30]) as lengths:
                name_size = int.from_bytes(lengths.read(2), "little")
                extra_size = int.from_bytes(lengths.read(2), "little")
            corrupt[omitted.header_offset + 30 + name_size + extra_size] ^= 1
            invalid = directory / "omitted-bad-crc.zip"
            invalid.write_bytes(corrupt)
            with zipfile.ZipFile(invalid) as reference:
                assert reference.testzip() == omitted.filename
            subprocess.run([str(binary), str(invalid), selected.filename, "refuse"], check=True)
            print("omitted member still fails the archive CRC gate")
            duplicate = directory / "duplicate.zip"
            with warnings.catch_warnings():
                warnings.simplefilter("ignore", UserWarning)
                with zipfile.ZipFile(duplicate, "w") as archive:
                    archive.writestr(fixture["selected"], b"first")
                    archive.writestr(fixture["selected"], b"second")
            with zipfile.ZipFile(duplicate) as reference:
                assert reference.namelist().count(fixture["selected"]) == 2
            subprocess.run([str(binary), str(duplicate), fixture["selected"], "refuse"], check=True)
            print("duplicate names fail closure after both valid CRCs")
