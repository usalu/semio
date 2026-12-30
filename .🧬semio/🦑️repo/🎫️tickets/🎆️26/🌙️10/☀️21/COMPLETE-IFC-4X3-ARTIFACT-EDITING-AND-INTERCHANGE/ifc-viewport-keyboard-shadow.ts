import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const source = resolve(process.env.IFC_VIEWPORT_KEYBOARD_SOURCE!);
const before = readFileSync(source, "utf8");
const anchor = "  canvas.onkeydown = event => {\n";
const candidate = before.replace(anchor, anchor +
  "    if (event.defaultPrevented || event.isComposing || event.altKey || event.ctrlKey || event.metaKey) return;\n");
assert.equal(before.split(anchor).length, 2);
assert.equal(createHash("sha256").update(before).digest("hex"),
  "2a8836424ca7bf335edb9d6652b755d7735281db5e4861939cdfa113e0a50d5f");
console.log(JSON.stringify({ viewportPostimage: createHash("sha256").update(candidate).digest("hex") }));

Bun.plugin({
  name: "test viewport keyboard candidate",
  setup(builder) {
    builder.onLoad({ filter: /viewport-input\.ts$/ }, args =>
      resolve(args.path) === source ? { contents: candidate, loader: "ts" } : undefined);
  },
});
