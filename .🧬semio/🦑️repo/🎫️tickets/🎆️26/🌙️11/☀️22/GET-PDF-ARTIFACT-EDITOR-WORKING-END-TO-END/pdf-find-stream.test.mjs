import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const fixture = JSON.parse(await readFile(new URL("./pdf-find-stream-cases.json", import.meta.url), "utf8"));
const alphabet = [...fixture.alphabet];
const fold = (character, exact) => [...(exact ? character : character.toLowerCase())];

function words(max, letters = alphabet) {
  const all = [""];
  let row = [""];
  for (let length = 1; length <= max; length++) {
    row = row.flatMap(prefix => letters.map(letter => prefix + letter));
    all.push(...row);
  }
  return all;
}

function compiled(query, exact) {
  const needle = [...query].flatMap(character => fold(character, exact));
  const prefix = needle.map(() => 0);
  let match = 0;
  for (let index = 1; index < needle.length; index++) {
    while (match > 0 && needle[index] !== needle[match]) match = prefix[match - 1];
    if (needle[index] === needle[match]) match++;
    prefix[index] = match;
  }
  const startBoundary = needle.map(() => undefined);
  return (text, comparisons, visit) => {
    const matches = [];
    if (!needle.length) return matches;
    let matched = 0, offset = 0, source = 0;
    const same = (character, at) => {
      if (comparisons) comparisons.count++;
      return character === needle[at];
    };
    for (const scalar of text) {
      const units = fold(scalar, exact);
      for (let index = 0; index < units.length; index++) {
        startBoundary[offset % needle.length] = index === 0 ? source : undefined;
        const character = units[index];
        while (matched > 0 && !same(character, matched)) matched = prefix[matched - 1];
        if (same(character, matched)) matched++;
        offset++;
        if (matched === needle.length) {
          const begin = offset - needle.length;
          const start = startBoundary[begin % needle.length];
          if (start !== undefined && index + 1 === units.length) {
            if (!visit) matches.push(begin);
            else if (!visit(begin, start, source + scalar.length)) return matches;
          }
          matched = prefix[matched - 1];
        }
      }
      source += scalar.length;
    }
    return matches;
  };
}

test("streamed match offsets preserve the portable corpus", () => {
  const hash = createHash("sha256");
  let cases = 0;
  const texts = words(fixture.textLength);
  for (const exact of [false, true]) {
    for (const query of words(fixture.queryLength)) {
      const search = compiled(query, exact);
      for (const text of texts) {
        hash.update(JSON.stringify(search(text)) + "\n");
        cases++;
      }
    }
  }
  const actual = hash.digest("hex");
  assert.equal(actual, fixture.expected);
  console.log(cases + " streamed lookup cases: " + actual);
});

test("long repeated prefixes have linear comparisons and no false match", () => {
  const { textLength, needleLength } = fixture.stress;
  const comparisons = { count: 0 };
  assert.deepEqual(compiled("a".repeat(needleLength - 1) + "b", true)("a".repeat(textLength), comparisons), []);
  assert.ok(comparisons.count <= 3 * textLength);
  console.log(comparisons.count + " streaming vs " + ((textLength - needleLength + 1) * needleLength) + " independent window comparisons");
});

function replaceWith(search, text, replacement, only, comparisons) {
  let found = false;
  let copied = 0;
  let result = "";
  search(text, comparisons, (offset, start, end) => {
    if (only !== undefined && offset > only) return false;
    if ((only === undefined || offset === only) && start >= copied) {
      result += text.slice(copied, start) + replacement;
      found = true;
      copied = end;
      return only === undefined;
    }
    return true;
  });
  return found ? result + text.slice(copied) : null;
}

test("streamed replacement agrees with independent substring and scalar boundaries", async () => {
  const cases = JSON.parse(await readFile(new URL("./pdf-replace-stream-cases.json", import.meta.url), "utf8"));
  const hash = createHash("sha256");
  let count = 0;
  const texts = words(cases.textLength, [...cases.alphabet]);
  for (const exact of [false, true]) {
    const prepared = texts.map(text => [text, [...text].flatMap(character => fold(character, exact)).length]);
    for (const query of words(cases.queryLength, [...cases.alphabet])) {
      const search = compiled(query, exact);
      for (const [text, length] of prepared) {
        for (let at = -1; at <= length; at++) {
          const result = replaceWith(search, text, cases.replacement, at < 0 ? undefined : at);
          hash.update(JSON.stringify(result) + "\n");
          count++;
        }
      }
    }
  }
  const actual = hash.digest("hex");
  assert.equal(actual, cases.expected);
  console.log(count + " streamed replacement cases: " + actual);
});

test("selected first replacement never scans a large suffix", () => {
  const comparisons = { count: 0 };
  const suffix = "a".repeat(200_000);
  assert.equal(replaceWith(compiled("ab", true), "ab" + suffix, "X", 0, comparisons), "X" + suffix);
  assert.equal(comparisons.count, 3);
});

test("mounted replacement uses the streaming range visitor", async () => {
  const source = await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🔍️search/🦀️.rs", import.meta.url), "utf8");
  const functionBody = source.slice(source.indexOf("pub fn replaced_text("), source.indexOf("pub fn page_hits"));
  assert.match(functionBody, /self\.visit\(text,/u);
  assert.doesNotMatch(functionBody, /indexed_fold\(|text\.chars\(\)\.collect\(/u);
});

