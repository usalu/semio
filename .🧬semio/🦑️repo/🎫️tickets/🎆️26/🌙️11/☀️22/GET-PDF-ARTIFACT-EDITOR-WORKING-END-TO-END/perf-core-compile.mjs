import { readFileSync } from "node:fs";
for (const [name, path] of [["stdio-pdf", process.argv[2]], ["stdio", process.argv[3]]]) {
  const zipped = readFileSync(path);
  let started = performance.now();
  const bytes = new Uint8Array(await new Response(new Blob([zipped]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
  const inflate = performance.now() - started;
  const before = process.memoryUsage().rss;
  started = performance.now();
  await WebAssembly.compile(bytes);
  console.log(`${name} gzip ${(zipped.length / 2 ** 20).toFixed(1)} MB core ${(bytes.length / 2 ** 20).toFixed(0)} MB inflate ${inflate.toFixed(0)} ms compile ${(performance.now() - started).toFixed(0)} ms rss +${((process.memoryUsage().rss - before) / 2 ** 20).toFixed(0)} MB`);
}
