
import { expect, test } from "bun:test";
const root = "\u270F\uFE0Fs/\u{1f50c}\uFE0Fplugins/\u{1f5c4}\uFE0Fstdio/\u{1f5ff}\uFE0Fartifacts/\u{1f58a}\uFE0Fdwg/\u{1f3c5}\uFE0Fstandards/\u{1f51f}ac1024/\u{1fa86}\uFE0Fsubsets/\u2733\uFE0Fany/\u270F\uFE0Feditor";
const editor = await Bun.file(root + "/\u{1f980}\uFE0F.rs").text();
const commands = await Bun.file(root + "/\u{1f3ae}\uFE0Fcommands/\u{1f980}\uFE0F.rs").text();

test("DWG commands and rendering carry their parent document", () => {
  expect(commands).toMatch(/pub fn run\(snapshot: &DwgSnapshot, parent_document: Option<&str>/);
  expect(commands).toMatch(/pub fn document_of\(snapshot: &DwgSnapshot, parent_document: Option<&str>/);
  expect(editor).toContain("commands::run(doc.snapshot, doc.parent_document_id(), &selection,");
  expect(editor).toContain("commands::document_of(doc.snapshot, doc.parent_document_id())");
  expect(editor).toMatch(/if session\.document != 0 && session\.document != document \{\s*session\.reset\(document\);\s*selection\.clear\(\);/);
});

test("DWG native reader admits paged sources and advances incrementally", () => {
  expect(editor).toContain("pub fn dwg_natural_stream(");
  expect(editor).toContain("impl semio_plugin::NaturalFileStream<DwgSnapshot> for DwgNaturalStream");
  expect(editor).toContain("const PAGED_NATURAL_SOURCE_MAXIMUM_BYTES: u32 = 16 * 1024 * 1024;");
  expect(editor).toContain("fn admit_paged_natural_file_decode_owner(");
  expect(editor).toContain("semio_plugin::admit_streamed_natural_decode(&mut None, source, contract");
  expect(editor).toContain("DwgSnapshotRead::open_bounded(");
  expect(editor).toContain("reader.step().map_err(dwg_media_error)");
});

test("DWG native save refuses an editor version mismatch", () => {
  expect(editor).toContain("pub fn native_output_version_refusal(snapshot: &DwgSnapshot, standard: &str)");
  expect(editor).toContain("native_output_version_refusal(snapshot, $dialect.standard.0)");
  expect(editor).toContain("(snapshot.version != expected)");
});
