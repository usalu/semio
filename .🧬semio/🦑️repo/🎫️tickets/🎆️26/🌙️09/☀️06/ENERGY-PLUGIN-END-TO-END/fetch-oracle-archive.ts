import {createHash} from "node:crypto";
import {createReadStream, createWriteStream} from "node:fs";
import {mkdir, rename, rm, stat} from "node:fs/promises";
import {dirname, resolve} from "node:path";
import {Readable, Transform} from "node:stream";
import {pipeline} from "node:stream/promises";

const [address, digest, length, path] = process.argv.slice(2);
const expectedBytes = Number(length);
if (!address || !digest || !/^[0-9a-f]{64}$/u.test(digest) || !path || !Number.isSafeInteger(expectedBytes) || expectedBytes <= 0) {
  throw Error("Expected the pinned archive URL, SHA-256, byte length and output path");
}
const result = resolve(path);
const partial = `${result}.${process.pid}.partial`;
const existing = await stat(result).catch(error => {
  if (error.code !== "ENOENT") throw error;
});

if (existing) {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(result)) hash.update(chunk);
  if (existing.size !== expectedBytes || hash.digest("hex") !== digest) throw Error("The existing oracle archive differs from the release pin");
  console.log(`Verified existing oracle archive ${expectedBytes} bytes`);
} else {
  await mkdir(dirname(result), {recursive: true});
  const response = await fetch(address, {signal: AbortSignal.timeout(240_000)});
  if (!response.ok || !response.body) throw Error(`The archive request returned HTTP ${response.status}`);
  const hash = createHash("sha256");
  let bytes = 0, progress = 0;
  const verify = new Transform({
    transform(chunk: Buffer, _encoding, finish) {
      bytes += chunk.length;
      if (bytes > expectedBytes) return finish(Error("The archive exceeded its pinned length"));
      hash.update(chunk);
      if (bytes - progress >= 32 * 1024 * 1024) {
        console.log(`Oracle archive ${bytes}/${expectedBytes} bytes`);
        progress = bytes;
      }
      finish(null, chunk);
    },
  });
  try {
    await pipeline(Readable.fromWeb(response.body), verify, createWriteStream(partial, {flags: "wx"}));
    if (bytes !== expectedBytes || hash.digest("hex") !== digest) throw Error("The downloaded oracle archive differs from the release pin");
    await rename(partial, result);
  } finally {
    await rm(partial, {force: true});
  }
  console.log(`Verified downloaded oracle archive ${bytes} bytes`);
}
