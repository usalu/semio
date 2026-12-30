/** 🦊️ Packs the installed Firefox XUL library for a declared fleet browser fixture. */
import { createHash } from "node:crypto";
import { createReadStream, createWriteStream } from "node:fs";
import { mkdir, rename, rm } from "node:fs/promises";
import { join } from "node:path";
import { pipeline } from "node:stream/promises";
import { Transform } from "node:stream";
import { createGzip } from "node:zlib";

const root = new URL("./🗑️generated/fl/", import.meta.url);
const source = join(process.argv[2], "firefox/Nightly.app/Contents/MacOS/XUL");
const output = new URL("xul.gz", root);
const temporary = new URL(`xul-${process.pid}.gz`, root);
await mkdir(root, { recursive: true });
const digest = createHash("sha256");
const hash = new Transform({ transform(chunk, _encoding, done) { digest.update(chunk); done(null, chunk); } });
try {
  await pipeline(createReadStream(source), hash, createGzip({ level: 2 }), createWriteStream(temporary, { flags: "wx" }));
  await rename(temporary, output);
  console.log(JSON.stringify({ sha256: digest.digest("hex") }));
} finally {
  await rm(temporary, { force: true });
}
