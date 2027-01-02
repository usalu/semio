import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { chmod, lstat, mkdir, mkdtemp, readFile, readdir, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { assertBrowserSuiteDependenciesV1, BROWSER_SUITE_FILES_V1, captureBrowserSuiteV1 } from "./bim-browser-suite.mjs";

type SourceRuntime = Readonly<{ root: string; sourceRoot: string; verify(): Promise<unknown> }>;
type FileIdentity = Readonly<{ path: string; size: number; sha256: string }>;
const links = ["🧰️framework", "✏️s", "🌎️hub", "node_modules"];
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const expand = (root: string, path: string) => join(root, ...path.split("/"));

async function readInput(root: string, path: string, signal?: AbortSignal) {
  const file = expand(root, path);
  assert.ok((await lstat(file)).isFile(), "Scoped suite input must be a regular file: " + path);
  const bytes = await readFile(file, { signal });
  return { path, sha256: hash(bytes), size: bytes.length, bytes };
}

function checkIdentity(actual: FileIdentity, expected: FileIdentity) {
  assert.equal(actual.size, expected.size, "Scoped suite size differs: " + expected.path);
  assert.equal(actual.sha256, expected.sha256, "Scoped suite bytes differ: " + expected.path);
}

/** 🔏 Seals an explicitly named scenario together with the standard browser suite and candidate runtime. */
export async function captureScopedBrowserSuiteV1({ folder, sourceRoot, supportRoot, paths, runtime, signal }: {
  folder: string; sourceRoot: string; supportRoot: string; paths: readonly string[];
  runtime?: SourceRuntime; signal?: AbortSignal;
}) {
  signal?.throwIfAborted();
  const known = new Set<string>(BROWSER_SUITE_FILES_V1);
  for (const path of paths) {
    assert.match(path, /^[a-z][a-z0-9-]*\.(?:mjs|ts)$/, "Invalid scoped suite path: " + path);
    assert.ok(!known.has(path), "Repeated scoped suite path: " + path);
    known.add(path);
  }
  const inputs = await Promise.all(paths.map(path => readInput(supportRoot, path, signal)));
  assertBrowserSuiteDependenciesV1(inputs, [...known]);
  const base = await captureBrowserSuiteV1({ folder, sourceRoot, runtime, signal });
  try {
    const standard: FileIdentity[] = base.manifest.files;
    assert.deepEqual(standard.map(row => row.path), BROWSER_SUITE_FILES_V1, "Captured standard suite input list differs");
    const files = Object.freeze([...standard, ...inputs.map(({ path, sha256, size }) => ({ path, sha256, size }))].map(row => Object.freeze(row)));
    const manifest = Object.freeze({ version: 1, files });
    const digest = hash(Buffer.from(JSON.stringify(manifest, null, 2) + "\n"));
    const capsule = await mkdtemp(join(resolve(folder), "s-"));
    const root = join(capsule, "a", "b", "c", "d", "e", "f", "g");
    const runtimeRoot = base.runtimeRoot;
    const directoryEntries = new Map<string, Set<string>>();
    const targets = new Map<string, string>();
    const written = new Set<string>();
    let closed = false;
    function rememberPath(path: string) {
      for (let child = path; child !== capsule; child = dirname(child)) {
        const parent = dirname(child);
        if (!directoryEntries.has(parent)) directoryEntries.set(parent, new Set());
        directoryEntries.get(parent)!.add(relative(parent, child));
      }
    }
    async function close() {
      if (closed) return;
      closed = true;
      for (const dir of directoryEntries.keys()) await chmod(dir, 0o700).catch(() => {});
      if (process.platform === "win32") for (const path of written) await chmod(path, 0o600).catch(() => {});
      await rm(capsule, { recursive: true, force: true });
    }
    async function verify() {
      signal?.throwIfAborted();
      assert.ok(!closed, "Scoped browser suite is closed");
      await runtime?.verify();
      assert.equal(await realpath(runtimeRoot), runtimeRoot, "Scoped suite runtime root changed");
      for (const [dir, names] of directoryEntries) {
        const info = await lstat(dir);
        assert.ok(info.isDirectory() && (process.platform === "win32" || !(info.mode & 0o222)), "Scoped suite directory changed: " + dir);
        assert.deepEqual(new Set(await readdir(dir)), names, "Scoped suite directory entries changed: " + dir);
      }
      for (const row of files) {
        const info = await lstat(expand(root, row.path));
        assert.ok(process.platform === "win32" || !(info.mode & 0o222), "Scoped suite input became writable: " + row.path);
        checkIdentity(await readInput(root, row.path, signal), row);
      }
      for (const [name, target] of targets) {
        const link = join(capsule, name);
        assert.ok((await lstat(link)).isSymbolicLink(), "Scoped suite junction changed: " + name);
        assert.equal(await realpath(link), target);
        assert.equal(await realpath(join(runtimeRoot, name)), target);
      }
      return true;
    }
    try {
      for (const name of links) {
        signal?.throwIfAborted();
        const target = await realpath(join(runtimeRoot, name)), link = join(capsule, name);
        targets.set(name, target);
        rememberPath(link);
        await symlink(target, link, process.platform === "win32" ? "junction" : "dir");
      }
      for (const [i, row] of files.entries()) {
        signal?.throwIfAborted();
        const input = i < standard.length ? await readInput(base.root, row.path, signal) : inputs[i - standard.length]!;
        checkIdentity(input, row);
        const destination = expand(root, row.path);
        assert.ok(destination.length <= 256, "Scoped suite path exceeds 256 characters: " + row.path);
        rememberPath(destination);
        await mkdir(dirname(destination), { recursive: true });
        await writeFile(destination, input.bytes, { flag: "wx", mode: 0o444, signal });
        written.add(destination);
        await chmod(destination, 0o444);
      }
      for (const dir of directoryEntries.keys()) await chmod(dir, 0o555);
      await base.verify();
      for (const input of inputs) checkIdentity(await readInput(supportRoot, input.path, signal), input);
      await verify();
      await base.close();
      return Object.freeze({ root, runtimeRoot, digest, manifest, verify, close });
    } catch (error) {
      await close();
      throw error;
    }
  } finally { await base.close(); }
}
