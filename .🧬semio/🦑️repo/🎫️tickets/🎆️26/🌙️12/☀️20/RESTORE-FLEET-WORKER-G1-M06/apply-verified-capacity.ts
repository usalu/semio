import { dlopen, FFIType } from "bun:ffi";
import { createHash, randomUUID } from "node:crypto";
import { lstatSync, mkdirSync, readFileSync, renameSync, unlinkSync, writeFileSync } from "node:fs";
import { basename, dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = process.cwd();
const generated = join(ticket, "🗑️generated");
const digest = (data: Uint8Array) => createHash("sha256").update(data).digest("hex");
const marker = ".cache/f/boot/rebaseline.json";
type Row = { path: string; old: string; next: string; candidate?: string; retainOld?: boolean };

const lib = dlopen("/usr/lib/libSystem.B.dylib", { renamex_np: { args: [FFIType.ptr, FFIType.ptr, FFIType.u32], returns: FFIType.i32 } });

/** 🔄️ Exchanges two files in a single Darwin filesystem operation. */
function exchange(first: string, second: string): void {
  if (lib.symbols.renamex_np(Buffer.from(first + "\0"), Buffer.from(second + "\0"), 2) !== 0) throw Error("Atomic file exchange failed");
}

/** 📍️ Checks the target's physical path stays inside this worktree. */
function ordinaryTarget(path: string): string {
  const target = resolve(root, path);
  const local = relative(root, target);
  if (!local || local.startsWith("..") || local !== path || target.length > 256) throw Error("Unusable worktree path");
  let current = root;
  for (const component of path.split("/").slice(0, -1)) {
    current = join(current, component);
    if (!lstatSync(current).isDirectory()) throw Error("Physical parent directory required");
  }
  if (!lstatSync(target).isFile()) throw Error("Physical target file required");
  return target;
}

/** 🧾️ Reads exact content from the fleet store. */
function blob(sha: string): Buffer {
  if (!/^[0-9a-f]{64}$/.test(sha)) throw Error("Store digest required");
  const content = readFileSync(join("/Volumes/semio-store/v1/blobs", sha.slice(0, 2), sha));
  if (digest(content) !== sha) throw Error("Store blob digest differs");
  return content;
}

/** 🧺️ Preserves an unexpected displaced file in the local recovery area. */
function preserve(staging: string, path: string, sha: string): string {
  const directory = join(root, ".cache", "f", "lost", "fleet-apply-" + randomUUID());
  mkdirSync(directory);
  const name = basename(path);
  const saved = join(directory, name);
  renameSync(staging, saved);
  writeFileSync(join(directory, ".lost.json"), JSON.stringify({ version: 1, bytes: lstatSync(saved).size, origin: "g1-m06", path, name, sha256: sha }), { flag: "wx" });
  return relative(root, saved);
}

try {
  if (process.argv[2] === "--test") {
    const first = join(generated, "exchange-a-" + randomUUID());
    const second = join(generated, "exchange-b-" + randomUUID());
    try {
      writeFileSync(first, "old", { flag: "wx" });
      writeFileSync(second, "new", { flag: "wx" });
      exchange(first, second);
      if (readFileSync(first, "utf8") !== "new" || readFileSync(second, "utf8") !== "old") throw Error("Exchange did not preserve both files");
      console.log("atomic exchange preserved both scratch files");
    } finally {
      for (const path of [first, second]) try { unlinkSync(path); } catch {}
    }
  } else {
    const rows = JSON.parse(readFileSync(join(generated, "verified-capacity-plan.json"), "utf8")) as Row[];
    if (!lstatSync(marker).isFile()) throw Error("Receive-only safeguard is absent");
    const items = rows.map(row => {
      const target = ordinaryTarget(row.path);
      const old = row.retainOld ? readFileSync(target) : blob(row.old);
      if (digest(old) !== row.old) throw Error("Original digest differs");
      if (row.candidate && basename(row.candidate) !== row.candidate) throw Error("Local candidate must be a file in the generated directory");
      const next = row.candidate ? readFileSync(join(generated, row.candidate)) : blob(row.next);
      if (digest(next) !== row.next) throw Error("Candidate digest differs");
      if (!readFileSync(target).equals(old)) throw Error("Worktree changed since verification: " + row.path);
      return { ...row, target, content: next, mode: lstatSync(target).mode & 0o777 };
    });
    for (const item of items) {
      const staging = join(generated, "exchange-" + randomUUID());
      writeFileSync(staging, item.content, { flag: "wx", mode: item.mode });
      let swapped = false;
      try {
        if (!lstatSync(marker).isFile() || digest(readFileSync(item.target)) !== item.old) throw Error("Safeguard or target changed: " + item.path);
        staleCheck(item.target);
        exchange(staging, item.target);
        swapped = true;
        const old = digest(readFileSync(staging));
        if (old !== item.old) {
          const saved = preserve(staging, item.path, old);
          throw Error("Concurrent write retained at " + saved);
        }
        if (item.retainOld) console.log(JSON.stringify({ retained: preserve(staging, item.path, old), digest: old }));
        else unlinkSync(staging);
        swapped = false;
        if (digest(readFileSync(item.target)) !== item.next) throw Error("Post-exchange digest differs: " + item.path);
        console.log(JSON.stringify({ exchanged: item.path, digest: item.next }));
      } finally {
        if (!swapped) try { unlinkSync(staging); } catch {}
      }
    }
  }
} finally {
  lib.close();
}

function staleCheck(file: string): void {
  if (!lstatSync(file).isFile()) throw Error("Target is no longer a physical file");
}
