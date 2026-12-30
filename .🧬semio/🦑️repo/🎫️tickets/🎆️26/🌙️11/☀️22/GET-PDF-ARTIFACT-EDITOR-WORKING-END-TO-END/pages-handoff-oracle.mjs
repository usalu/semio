import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

const { parse } = createRequire(join(process.cwd(), "package.json"))("parse5");
const fixture = JSON.parse(readFileSync(new URL("./pages-handoff-cases.json", import.meta.url), "utf8"));
const origin = new URL("https://pdf.semio-tech.com/");
for (const [html, expected] of [
  [fixture.entry, Object.keys(fixture.assets)],
  [fixture.broken.entry, [fixture.broken.path]],
  [fixture.replacement.entry, Object.keys(fixture.replacement.assets)],
]) {
  const paths = [];
  const nodes = [parse(html)];
  while (nodes.length) {
    const node = nodes.pop();
    for (const { name, value } of node.attrs ?? []) {
      if (name !== "src" && name !== "href") continue;
      const link = new URL(value, origin);
      if (link.origin === origin.origin) paths.push(decodeURIComponent(link.pathname.slice(1)));
    }
    nodes.push(...(node.childNodes ?? []));
  }
  assert.deepEqual(paths.sort(), expected.sort());
}
