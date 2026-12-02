import { writeSync } from "node:fs";
import { pathToFileURL } from "node:url";

const entry = process.argv[2];
process.argv.splice(1, 1);
for (const [stream, fd] of [[process.stdout, 1], [process.stderr, 2]]) {
  stream.write = (chunk, encoding, callback) => {
    writeSync(fd, typeof chunk === "string" ? chunk : Buffer.from(chunk));
    if (typeof encoding === "function") encoding();
    else if (callback) callback();
    return true;
  };
}
await import(pathToFileURL(entry).href);
