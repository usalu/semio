import { expect, test } from "bun:test";
import { build } from "./natural-idf-save-producer-stage";

test("the pinned producer distinguishes loss from encoder failure", async () => {
  const files = build();
  const encoder = files[0].after;
  expect(encoder.match(/return Err\(NaturalIdfError::Loss\)/g)).toHaveLength(2);
  expect(encoder).toContain("NaturalIdfError::Encoding(error.to_string())");
  expect(encoder.indexOf("!document.notices.is_empty()")).toBeLessThan(encoder.indexOf("write_document(&document.value).map(String::into_bytes)"));
  expect(files[1].after).toContain("MediaError::declared(natural_file::NATURAL_IDF_LOSS_CODE.to_owned(), Vec::new()).unwrap()");
  expect(files[1].after).toContain("NaturalIdfError::Encoding(detail) => semio_plugin::MediaError::Payload");
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try { for (const file of files) { const tree = parser.parse(file.after); expect(tree.rootNode.hasError()).toBe(false); tree.delete(); } }
  finally { parser.delete(); }
});
