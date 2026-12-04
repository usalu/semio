import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { FONT_ASSET } from "../../../../../../../../🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { MODULE_SHARD_DIRECTORY } from "../../../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { qualifiedSharedDigestV1 } from "../🔖️support.ts";

test("shared activation includes exact vendor, shard, font and package", async () => {
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(),"semio-support-")), modules=join(root,"modules"), font=join(root,"font");
  try {
    mkdirSync(join(modules,PREVIEW2_VENDOR_RELATIVE),{recursive:true}); mkdirSync(join(modules,MODULE_SHARD_DIRECTORY),{recursive:true}); mkdirSync(font);
    const rows = [[`${PREVIEW2_VENDOR_RELATIVE}/vendor.js`,"vendor"],[`${MODULE_SHARD_DIRECTORY}/worker.js`,"shard"],[FONT_ASSET,"font"]] as const;
    for (const [name,text] of rows) writeFileSync(name===FONT_ASSET?join(font,name):join(modules,name),text);
    const hash=createHash("sha256"); for (const [name,text] of [...rows].sort(([a],[b])=>a<b?-1:a>b?1:0)) hash.update(JSON.stringify([name,Buffer.byteLength(text)])+"\n").update(text);
    const expected=createHash("sha256").update(hash.digest("hex")+"package").digest("hex");
    expect(await qualifiedSharedDigestV1(modules,join(font,FONT_ASSET),"package")).toBe(expected);
  } finally { rmSync(root,{recursive:true,force:true}); }
});
