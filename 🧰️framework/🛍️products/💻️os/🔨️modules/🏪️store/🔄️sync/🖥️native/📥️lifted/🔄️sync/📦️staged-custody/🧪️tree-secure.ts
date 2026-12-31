import { test, expect } from "bun:test";
import Ajv from "ajv";

test("tree custody and archive admission stay distinct", async () => {
  const cases = await Bun.file(new URL("./🧪️tree-secure.json", import.meta.url)).json();
  const schema = await Bun.file(new URL("./🧬️tree-secure.json", import.meta.url)).json();
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) {
    const secured = row.authorized && row.root_present && row.children_present && row.valid_tree && !row.cancelled && row.destination_writable;
    expect(secured).toBe(row.secure);
    expect(secured && row.archive_accepted).toBe(row.publish);
  }
});

test("worker proof is issued only after bounded full-tree verification and commit", async () => {
  const source = await Bun.file(new URL("./🧩️membership.rs", import.meta.url)).text();
  const read = source.indexOf("self._source.read(&link.hash)");
  const validate = source.indexOf("byte_links(&link, &bytes)", read);
  const write = source.indexOf("batch.put(&link.hash, &bytes)", validate);
  const commit = source.indexOf("batch.commit()?", write);
  const proof = source.indexOf("Ok(CatalogSecuredTree", commit);
  expect(read).toBeGreaterThanOrEqual(0);
  expect(validate).toBeGreaterThan(read);
  expect(write).toBeGreaterThan(validate);
  expect(commit).toBeGreaterThan(write);
  expect(proof).toBeGreaterThan(commit);
  expect(source).toContain("try_reserve_exact(frontier_limit)");
  expect(source).toContain("visited.try_reserve(node_limit)");
  expect(source).toContain("if cancelled() { return Err(BlobError::Cancelled); }");
});

test("existing destination comparison stays bounded", async () => {
  const source = await Bun.file(new URL("../../../../../../../../../🔨️modules/📁️filesystem/🫙️blob-folder/🦀️.rs", import.meta.url)).text();
  const begin = source.indexOf("fn holds(path:");
  const end = source.indexOf("fn publish(", begin);
  const comparison = source.slice(begin, end);
  expect(begin).toBeGreaterThanOrEqual(0);
  expect(end).toBeGreaterThan(begin);
  expect(comparison).toContain("let mut buffer = [0; 8192]");
  expect(comparison).toContain("remaining.min(buffer.len() - 1) + 1");
  expect(comparison).not.toContain("fs::read(path)");
});

test("byte-tree frontier and node limits hold at schema boundaries", async () => {
  const cases = await Bun.file(new URL("./🧪️tree-bounds.json", import.meta.url)).json();
  const schema = await Bun.file(new URL("./🧬️tree-bounds.json", import.meta.url)).json();
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const row of cases) {
    const leaves = Math.ceil(row.bytes / 65536);
    let level = leaves, nodes = leaves, height = 0;
    while (level > 1) { level = Math.ceil(level / 2048); nodes += level; height++; }
    expect(nodes).toBe(row.nodes);
    expect(Math.min(leaves, 1 + height * 2047)).toBe(row.frontier);
  }
});
