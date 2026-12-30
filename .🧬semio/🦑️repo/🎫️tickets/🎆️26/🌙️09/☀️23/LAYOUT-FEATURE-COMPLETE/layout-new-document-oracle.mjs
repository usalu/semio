/** 🆕️ Independently checks the authored Blank DSL measurements and File New route. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createToken, Lexer } from "chevrotain";

const root = process.argv[2] ?? process.cwd();
const os = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules");
const shell = join(os, "📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost");
const owner = join(root, "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any");
const read = file => readFile(file, "utf8");
const [fixture, blank, editor, adapter, transfer, command] = await Promise.all([
  read(join(owner, "✏️editor/🧪️tests/🔬️unit/new-document.json")).then(JSON.parse),
  read(join(owner, "🖼️assets/📄️blank/🗣️.dsl.semio")),
  read(join(owner, "✏️editor/🕹️layout-play-app/🦀️.rs")),
  read(join(os, "🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs")),
  read(join(shell, "📤️document-transfer-tabs/🔶️scope/🟦️.tsx")),
  read(join(shell, "🆕️new-document/🧫️fixtures/🔣️.json")).then(JSON.parse),
]);
const lexer = new Lexer([
  createToken({ name: "Space", pattern: /\s+/u, group: Lexer.SKIPPED }),
  createToken({ name: "Quoted", pattern: /"(?:[^"\\]|\\.)*"/u }),
  createToken({ name: "Delimiter", pattern: /[{}\[\]=:]/u }),
  createToken({ name: "Atom", pattern: /[A-Za-z0-9._-]+/u }),
]);
const { errors, tokens } = lexer.tokenize(blank.split("\n").slice(1).join("\n"));
assert.deepEqual(errors, []);
const images = tokens.map(token => token.image);
const within = (field, from, to) => {
  const start = images.indexOf(field, from);
  assert.ok(start >= 0);
  assert.equal(images[start + 1], field === "margins" || field === "frames" ? from : "=");
  const open = images.indexOf(from, start + 1);
  for (let cursor = open + 1, depth = 1; cursor < images.length; cursor++) {
    if (images[cursor] === from) depth++;
    if (images[cursor] === to && --depth === 0) return images.slice(open + 1, cursor);
  }
  throw Error(`unclosed ${field}`);
};
const pages = within("pages", "[", "]");
const key = (rows, label) => {
  const index = rows.indexOf(label);
  assert.notEqual(index, -1, label);
  assert.equal(rows[index + 1], "=");
  return rows[index + 2];
};
const onePage = pages.slice(0, pages.indexOf("margins"));
assert.equal(pages.filter((part, i) => part === "spread-id" && pages[i + 1] === "=").length, fixture.new.pageCount);
assert.equal(key(onePage, "id"), fixture.new.pageId);
for (const [i, field] of ["width", "height"].entries()) {
  assert.ok(Math.abs(Number(key(onePage, field)) * 25.4 / 72 - fixture.new.sizeMm[i]) < 1e-10);
}
for (const side of ["top", "right", "bottom", "left"]) {
  assert.equal(Number(key(within("margins", "{", "}"), side)), fixture.new.marginPt);
}
assert.equal(within("frames", "{", "}").length, fixture.new.frameCount);
assert.equal(within("stories", "[", "]").length, fixture.new.storyCount);
assert.equal(within("links", "[", "]").length, fixture.new.linkCount);
assert.match(transfer, /create: \(\) => handle\.createApp\(app\.id\)[\s\S]*buildActiveExampleAction\(app\.controllerId, EMPTY_EXAMPLE_ID\)[\s\S]*keepProgramDocument/u);
assert.match(adapter, /if example_id\.is_empty\(\) \{[\s\S]{1,250}E::empty_example_birth\(\)/u);
assert.equal(command.commandId, "os.newDocument");
assert.equal(command.chord, "alt+n");
assert.match(editor, /fn reference_birth\(\)[\s\S]{1,300}default_document\(\)/u);
assert.match(editor, /fn empty_example_birth\(\)[\s\S]{1,350}parse_dsl\([\s\S]{0,80}blank::PRIMARY_TEXT\)/u);
console.log("File New resolves the independent one-page A4 Blank DSL and retains Demo reference birth");
