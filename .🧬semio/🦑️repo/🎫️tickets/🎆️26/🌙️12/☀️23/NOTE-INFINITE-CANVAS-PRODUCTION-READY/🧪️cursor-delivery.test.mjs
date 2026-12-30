import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import postcss from "postcss";
import { inlineNoteCursors } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🗒️note/🏗️builder/🌐️vite/👆️cursor.ts";

test("the built stylesheet keeps themed cursor images available without network access", async () => {
  const asset = "👆️cursor/🎯️crosshair/☀️light.svg";
  const stylesheet = `:root{--cursor-crosshair:url("/🖼️assets/${asset}") 16 16,crosshair;--font-src:url("/🖼️assets/font.woff2")}`;
  const { css } = await postcss([inlineNoteCursors(process.cwd())]).process(stylesheet, { from: undefined });
  const encoded = /data:image\/svg\+xml;base64,([^"]+)"/u.exec(css)?.[1];
  assert.ok(encoded);
  assert.deepEqual(Buffer.from(encoded, "base64"), readFileSync(join("🧰️framework/🔨️modules/🖼️assets", asset)));
  assert.match(css, /"\) 16 16,crosshair/u);
  assert.match(css, /url\("\/🖼️assets\/font\.woff2"\)/u);
});
