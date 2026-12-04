import assert from "node:assert/strict";
import { mkdir, realpath } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const buildRoot = await realpath("E:/t/sqlite-stage/build");
const nativeManifest = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/🪶️sqlite/📦️packages/🦀️rust");
const artifactRoot = fileURLToPath(new URL("./🗑️generated/sqlite-stage-adapter-suite", import.meta.url));
const buildLeaf = process.argv[2] ?? "hub-sqlite-adapter-stage-direct-actor-handback.log";
assert.match(buildLeaf, /^[a-z0-9-]+[.]log$/u);
const buildLog = new URL("./🗑️generated/" + buildLeaf, import.meta.url);
const end = performance.now() + 6 * 60 * 60 * 1000;

async function linkedTestExecutable() {
  while (performance.now() < end) {
    const file = Bun.file(buildLog);
    if (await file.exists()) {
      const header = await file.slice(0, 2).bytes();
      const utf16 = header[0] === 255 && header[1] === 254;
      const start = Math.max(0, file.size - 262144);
      const tail = new TextDecoder(utf16 ? "utf-16le" : "utf-8").decode(
        await file.slice(utf16 ? start - (start % 2) : start).bytes(),
      );
      assert.ok(!/^error(?:\[E\d+\])?:|^test result: FAILED/m.test(tail), "The current SQLite stage build or its requested test failed");
      if (/^test result: ok\. 1 passed; 0 failed;/m.test(tail)) {
        const match = /^\s*Running unittests .* \(([^)\r\n]+(?:db_storage_sqlite|semio_os_kernel_db_storage_sqlite)-[0-9a-f]+\.exe)\)\s*$/m.exec(tail);
        assert.ok(match, "Missing exact linked SQLite test executable in Cargo output");
        const program = await realpath(resolve(match[1]));
        const location = relative(buildRoot, program);
        assert.ok(location && !isAbsolute(location) && location !== ".." && !location.startsWith(".." + sep),
          "The test executable must remain inside the staged E: build root");
        return program;
      }
    }
    await Bun.sleep(10000);
  }
  throw Error("Timed out waiting for the current linked SQLite adapter test");
}

await mkdir(artifactRoot, { recursive: true });
const program = await linkedTestExecutable();
console.log(JSON.stringify({ program, nativeManifest, artifactRoot }));
const tests = Bun.spawn([program, "--test-threads=1"], {
  cwd: nativeManifest, stdin: "ignore", stdout: "inherit", stderr: "inherit",
  env: { ...process.env, CARGO_MANIFEST_DIR: nativeManifest, SEMIO_TEST_ARTIFACT_DIR: artifactRoot, RUST_MIN_STACK: "67108864" },
});
process.exitCode = await tests.exited;
