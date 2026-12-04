import { createHash } from "node:crypto";
import { createReadStream, createWriteStream } from "node:fs";
import { lstat, mkdir, mkdtemp, open, rename, rm, writeFile } from "node:fs/promises";
import { isAbsolute, join, relative, sep } from "node:path";
import { Transform } from "node:stream";
import { pipeline } from "node:stream/promises";
import { findWorkspaceRoot } from "@semio-tech/process/routing";

const generated = join(import.meta.dir, "🗑️generated");
const [logName, roster, ...extra] = process.argv.slice(2);
if (!logName || !/^wasm-[a-z0-9-]+\.log$/u.test(logName) || (roster !== "pdf" && roster !== "connected" && roster !== "prerequisites" && roster !== "space" && roster !== "stdio" && roster !== "pdf-export") || extra.length) throw Error("Expected managed WASM log basename and a component roster");
const log = join(generated, logName);
const laneRoot = join(findWorkspaceRoot(import.meta.dir), ".cache", "b", "r", "m", "u", "l");
const pdf = ["stdio-pdf", "stdio-pdf-1-4", "stdio-pdf-1-7-editors", "stdio-pdf-1-7-viewers"], prerequisites = ["space", "stdio"];
const selected = { pdf, prerequisites, connected: [...pdf, ...prerequisites], "pdf-export": ["stdio-pdf", "stdio-pdf-1-7-editors"], space: ["space"], stdio: ["stdio"] };
const names = selected[roster].map(name => `semio_hub_${name.replaceAll("-", "_")}_component.wasm`);
const abort = new AbortController();
const stop = () => abort.abort();
process.once("SIGINT", stop).once("SIGTERM", stop);
type Stamp = { dev: string; ino: string; size: string; mtimeNs: string; ctimeNs: string };
type Entry = { name: string; sha256: string; stamp: Stamp };
const stamp = (s: Awaited<ReturnType<typeof lstat>> & { dev: bigint; ino: bigint; size: bigint; mtimeNs: bigint; ctimeNs: bigint }): Stamp => ({ dev: String(s.dev), ino: String(s.ino), size: String(s.size), mtimeNs: String(s.mtimeNs), ctimeNs: String(s.ctimeNs) });
async function fileStamp(path: string): Promise<Stamp> {
  const s = await lstat(path, { bigint: true });
  if (!s.isFile() || s.isSymbolicLink() || s.size === 0n) throw Error("A nonempty regular Cargo artifact is required");
  return stamp(s);
}
const same = (left: Stamp, right: Stamp) => JSON.stringify(left) === JSON.stringify(right);
async function digest(path: string): Promise<string> {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path, { signal: abort.signal })) hash.update(chunk);
  return hash.digest("hex");
}
async function capture(source: string, destination: string): Promise<Entry> {
  const before = await fileStamp(source), temporary = destination + ".pending", hash = createHash("sha256");
  try {
    await pipeline(createReadStream(source), new Transform({ transform(chunk, _encoding, done) { hash.update(chunk); done(null, chunk); } }), createWriteStream(temporary, { flags: "w" }), { signal: abort.signal });
    const sha256 = hash.digest("hex");
    if (!same(before, await fileStamp(source)) || sha256 !== await digest(source) || !same(before, await fileStamp(source)) || sha256 !== await digest(temporary)) throw Error("Cargo artifact changed while copying");
    await rename(temporary, destination);
    return { name: destination.split(/[\\/]/u).pop()!, sha256, stamp: before };
  } finally { await rm(temporary, { force: true }); }
}
async function publish(path: string, value: unknown): Promise<void> {
  const pending = path + ".pending";
  await writeFile(pending, JSON.stringify(value, null, 2) + "\n");
  await rename(pending, path);
}

await mkdir(generated, { recursive: true });
const directory = await mkdtemp(join(generated, `${roster}-custody-`));
process.stdout.write(`Partial artifact directory: ${directory}\n`);
const entries = new Map<string, Entry>();
let offset = 0, tail = "", target: string | undefined, finished = false, failure: string | undefined;
const decoder = new TextDecoder();
while (!abort.signal.aborted) {
  try {
    const reader = await open(log, "r");
    try {
      const size = (await reader.stat()).size;
      if (size < offset) throw Error("Original managed log was truncated");
      const buffer = Buffer.alloc(65536);
      while (offset < size) {
        const { bytesRead } = await reader.read(buffer, 0, Math.min(buffer.length, size - offset), offset);
        if (!bytesRead) break;
        offset += bytesRead;
        tail += decoder.decode(buffer.subarray(0, bytesRead), { stream: true });
        if (tail.length > 1048576 && !tail.includes("\n")) throw Error("Managed log line exceeds observer limit");
        const lines = tail.split("\n"); tail = lines.pop()!;
        for (const raw of lines) {
          const line = raw.trim();
          if (line.startsWith("CARGO_TARGET_DIR=")) {
            const found = line.slice("CARGO_TARGET_DIR=".length);
            if (!isAbsolute(found)) throw Error("Absolute managed Cargo target required");
            const parts = relative(laneRoot, found).split(sep);
            if (parts.length === 2 && parts[0] !== ".." && parts[0] !== "" && /^t-[a-zA-Z0-9-]+$/u.test(parts[1]!)) {
              if (target !== found) { target = found; finished = false; entries.clear(); }
            }
          }
          if (target && /^Finished\s+`prototype`\s+profile\b/u.test(line)) finished = true;
          if (/^error: (?:could not compile\b|repo cargo .+ exited with\b)/u.test(line)) failure = line;
        }
      }
    } finally { await reader.close(); }
    if (failure) { await publish(join(directory, "failure.json"), { version: 1, state: "failed", log, target, failure, files: [...entries.values()] }); process.stderr.write(`${failure}\n`); process.exitCode = 1; break; }
    if (target) {
      const sourceDir = join(target, "wasm32-wasip2", "prototype");
      for (const name of names) {
        if (abort.signal.aborted) break;
        try {
          const source = join(sourceDir, name), current = await fileStamp(source), previous = entries.get(name);
          if (!previous || !same(current, previous.stamp)) {
            entries.set(name, await capture(source, join(directory, name)));
            await publish(join(directory, "partial.json"), { version: 1, state: "partial", log, target, files: [...entries.values()] });
            process.stdout.write(`Captured ${name}\n`);
          }
        } catch (error) {
          if (abort.signal.aborted) break;
          const code = (error as NodeJS.ErrnoException).code;
          if (code !== "ENOENT" && code !== "ENOTDIR") process.stderr.write(`Waiting for stable ${name}: ${String(error)}\n`);
        }
      }
      if (finished && entries.size === names.length && !abort.signal.aborted) {
        let current = true;
        for (const name of names) {
          try { const entry = entries.get(name)!, source = join(sourceDir, name); if (!same(entry.stamp, await fileStamp(source)) || entry.sha256 !== await digest(source) || !same(entry.stamp, await fileStamp(source)) || entry.sha256 !== await digest(join(directory, name))) current = false; }
          catch { current = false; }
          if (!current) break;
        }
        if (current) {
          await publish(join(directory, "receipt.json"), { version: 1, state: "complete", log, target, cargoFinished: "prototype", files: names.map(name => entries.get(name)) });
          process.stdout.write(`Complete artifact receipt: ${join(directory, "receipt.json")}\n`);
          break;
        }
      }
    }
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
  }
  await new Promise<void>(resolve => { const done = () => { clearTimeout(timer); abort.signal.removeEventListener("abort", done); resolve(); }; const timer = setTimeout(done, 1000); abort.signal.addEventListener("abort", done, { once: true }); });
}
process.off("SIGINT", stop).off("SIGTERM", stop);
