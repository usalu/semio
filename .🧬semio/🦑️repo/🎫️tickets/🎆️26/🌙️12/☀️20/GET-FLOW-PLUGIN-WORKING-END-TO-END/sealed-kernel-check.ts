/** 🩺️ Starts the kernel that the sealed store holds exactly as the self-check of a candidate door does, and prints its output and exit status (read-only). */
import { spawnSync } from "node:child_process";
import { existsSync, statSync } from "node:fs";
const root = process.cwd(), base = root + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const sealed = await import(base + "🏗️build/🏛️sealed/🟦️.ts"), door = await import(base + "🏗️build/🏛️sealed/🚪️entry/🚀️kernel/🟦️.ts");
const launch = await import(base + "🏗️build/📥️source/🔏️closure/🍞️bun/🚚️launch/🟨️.mjs");
const policy = sealed.sealedPolicyV1, entry = door.doorKernelEntryV1(process.env), store = sealed.sealedEntryOfV1(root, entry, policy), pointer = sealed.readSealedPointerV1(store);
console.log("entry", entry, "\nstore", store.directory, "\npointer", JSON.stringify(pointer)?.slice(0, 600));
if (pointer) {
  const snapshot = store.snapshot(pointer.digest), loader = sealed.readSealedLoaderV1(store, pointer);
  console.log("snapshot", existsSync(snapshot) ? `${statSync(snapshot).size} B ${statSync(snapshot).mtime.toISOString()}` : "MISSING", "loader", loader?.length ?? "MISSING");
  if (loader) {
    const args = launch.capturedLoaderArgumentsV1(loader, [pointer.digest, policy.check.argument + pointer.digest], store.directory);
    const run = spawnSync(process.execPath, args, { cwd: root, env: { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_CAPTURED_SOURCE_FILE: snapshot }, encoding: "utf8", timeout: 60000 });
    console.log("exit", run.status, run.signal, "\nstdout", run.stdout.slice(-900), "\nstderr", run.stderr.slice(-2500));
  }
}
