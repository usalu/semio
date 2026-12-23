/** ⏱️ Times every startup stage and line of `remote-cache serve` on an empty folder, for the tree at the given root: repo <this file> <root> */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = process.argv[2]!,
  library = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),
  began = performance.now(),
  note = (text: string) => console.log(((performance.now() - began) / 1000).toFixed(1).padStart(6), "s", text.slice(0, 110));
const { serveRemoteCacheV1 } = await import(join(library, "🏗️build/🌐️remote-cache/⌨️command/🟦️.ts"));
note("command imported");
const { nxRemoteCacheToolV1 } = await import(join(library, "⚡️caching/🚀️bootstrap/🛠️tools/🌐️remote-cache/🟦️.ts"));
const { bazelRemoteCacheToolV1 } = await import(join(library, "🏗️build/🔧️tools/🏗️bazel/🌐️remote-cache/🟦️.ts"));
note("tools imported");
const folder = mkdtempSync(join(tmpdir(), "rcache-timing-")),
  controller = new AbortController();
await serveRemoteCacheV1(["--port", "0", "--directory", "store", "--max-bytes", "1048576", "--language", "en"], {
  root: folder,
  environment: { SEMIO_REMOTE_CACHE_SERVER_WRITE_TOKEN: "write-token-7" },
  signal: controller.signal,
  progress: async (stage: string) => note("stage " + stage),
  write: (line: string) => {
    note("line " + line);
    if (line.startsWith("[remote-cache] listening ")) controller.abort();
  },
  tools: async () => [nxRemoteCacheToolV1(), bazelRemoteCacheToolV1()],
});
note("stopped");
rmSync(folder, { recursive: true, force: true });
