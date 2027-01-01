import { createHash } from "node:crypto";
import { chmod, lstat, mkdir, mkdtemp, readFile, readdir, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { dirname, join, posix, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
export const BROWSER_SUITE_FILES_V1 = Object.freeze([
  "bim-build-dependency-projection.ts", "bim-build-dependency-scope.ts", "bim-browser-runtime.ts", "bim-candidate-planned-runtime.ts", "bim-dependency-inputs.ts", "bim-private-build-runtime.ts", "bim-private-workspace.ts",
  "bim-acceptance-gaps.ts", "bim-acceptance-runner.mjs", "bim-archive-source.mjs", "bim-browser-expectations.json",
  "bim-browser-suite.mjs", "bim-browser-library-save.mjs", "bim-browser-routes.mjs", "bim-browser-smoke.ts",
  "bim-candidate-publication.mjs", "bim-compiled-component.ts", "bim-console-sample.mjs",
  "bim-document-list.ts", "bim-documents.ts", "bim-editor-driver.ts", "bim-editor-speed.ts",
  "bim-evidence.ts", "bim-example-selection-probe.mjs", "bim-export-navigation.mjs",
  "bim-folder-write-trial.mjs", "bim-gaps-ifc.py", "bim-gbxml-guard.mjs", "bim-hold-camera.ts",
  "bim-house-exports-oracle.py", "bim-house-pair-evidence.mjs", "bim-house-paired-oracle.py", "bim-import-active-workbench.ts",
  "bim-house-single-format-oracle.py", "bim-ifc-oracle.py", "bim-large-ifc.ts", "bim-library-two-tab.ts",
  "bim-model-from-scratch-ifc.py", "bim-model-from-scratch-plan.ts", "bim-model-from-scratch.ts",
  "bim-narrow-accessibility.ts", "bim-narrow-accessibility.vectors.json", "bim-plan-outline-acceptance.ts", "bim-plan-outline-acceptance.vectors.json", "bim-section-outline-acceptance.ts", "bim-pages-acceptance-bundle.mjs",
  "bim-pages-visual-verdict.mjs", "bim-png-evidence.mjs", "bim-proof-publication.mjs", "bim-quarantined-build.schema.json", "bim-replay-hook.mjs",
  "bim-scene-paging-trial.mjs", "bim-schedule-rows.json", "bim-site-route.mjs", "bim-small-house-ifc.py",
  "bim-small-house-plan.ts", "bim-small-house.ts", "bim-smoke-mode.mjs", "bim-speed-models.json", "bim-speed-proof.ts", "bim-speed-run.ts",
  "bim-static-archive-probe.mjs", "bim-static-core.mjs", "bim-steps.ts", "bim-typed-distance.ts",
  "bim-wall-preview.ts", "bim_oracle_paths.py", "bim-world-format-oracle.py", "bim-world-format-oracle.ts",
  "cancel-durability-ifc.py", "cancel-durability.mjs", "offline-edit.mjs", "pages-install.ts",
  "site/compact-candidate.mjs", "site/compact-host.mjs", "site/range.mjs", "site/release.mjs",
  "site/upgrade.mjs", "site/upgrade-proof-run.mjs", "site/upgrade-wall.mjs", "site/upgrade-release.mjs",
  "site/pages-server.mjs", "site/retained.mjs", "site/lib-1229.mjs", "site/import-large-1228.mjs",
  "site/upgrade-custody.mjs", "site/upgrade-owned.mjs", "site/upgrade-proof.mjs", "site/window-surface.mjs", "verify-bim-publication.ts",
]);
const digest = bytes => createHash("sha256").update(bytes).digest("hex");
const serial = manifest => Buffer.from(JSON.stringify(manifest, null, 2) + "\n");
const target = (root, path) => join(root, ...path.split("/"));
const scheduleDraft = join(here, "🗑️generated", "bim-schedule-acceptance-viewport-persistence-stage");
const scheduleOverrides = new Map([
  ["bim-acceptance-gaps.ts", {
    before: "6c3c527dc11c22fd39ad0c5e3926d211b82dae2303c8beaaa5cdb98db7e2e2d2",
    after: "6b41105868c0a411ed6a9679b50e5115d0b239cc27b4be4a360c8187a02852bd",
  }],
  ["bim-schedule-place-mounted.ts", { after: "d8da0303ed9e2ffa522d5e6f9de1f49d3588b5d327badf2042a7f72e13a65ca1" }],
]);


export function assertBrowserSuiteDependenciesV1(files, paths = BROWSER_SUITE_FILES_V1) {
  const known = new Set(paths);
  for (const { path, bytes } of files) {
    const source = bytes.toString("utf8");
    if (/\.(?:mjs|js|ts|tsx)$/.test(path)) {
      for (const match of source.matchAll(/(?:from\s*|import\s*\(?|new\s+URL\s*\()\s*["']((?:\.\.?\/)[^"']+)["']/g)) {
        const dependency = posix.normalize(posix.join(posix.dirname(path), match[1]));
        if (!dependency.startsWith("../") && !known.has(dependency)) throw Error("Unreviewed suite dependency: " + path + " -> " + dependency);
      }
    }
    if (path.endsWith(".py")) {
      for (const match of source.matchAll(/^\s*(?:from|import)\s+(bim_[A-Za-z0-9_]+)/gm)) {
        const dependency = posix.join(posix.dirname(path), match[1] + ".py");
        if (!known.has(dependency)) throw Error("Unreviewed Python dependency: " + path + " -> " + dependency);
      }
    }
  }
}

async function authored(signal, profile) {
  if (profile !== "standard" && profile !== "schedule-outline") throw Error("Unknown browser suite profile");
  const schedule = profile === "schedule-outline";
  const paths = schedule ? [...BROWSER_SUITE_FILES_V1, "bim-schedule-place-mounted.ts"] : BROWSER_SUITE_FILES_V1;
  let overrideRoot = here;
  if (schedule) {
    const gapPath = "bim-acceptance-gaps.ts";
    const gap = scheduleOverrides.get(gapPath);
    const current = digest(await readFile(target(here, gapPath), { signal }));
    if (current === gap.before) overrideRoot = scheduleDraft;
    else if (current !== gap.after) throw Error("Reviewed browser suite preimage changed: " + gapPath);
  }
  const files = [];
  for (const path of paths) {
    signal?.throwIfAborted();
    const change = schedule ? scheduleOverrides.get(path) : undefined;
    const file = target(change ? overrideRoot : here, path);
    if (!(await lstat(file)).isFile()) throw Error("Suite input is not a regular file: " + path);
    const bytes = await readFile(file, { signal });
    const sha256 = digest(bytes);
    if (change && sha256 !== change.after) throw Error("Reviewed browser suite draft changed: " + path);
    files.push({ path, size: bytes.length, sha256, bytes });
  }
  assertBrowserSuiteDependenciesV1(files, paths);
  return files;
}

/** 🔒️ Returns the stable authored suite identity, independent of capsule and candidate paths. */
export async function browserSuiteIdentityV1({ signal, profile = "standard" } = {}) {
  const first = await authored(signal, profile), second = await authored(signal, profile);
  const manifest = { version: 1, files: first.map(({ path, size, sha256 }) => ({ path, size, sha256 })) };
  if (first.some((row, i) => row.sha256 !== second[i].sha256 || row.size !== second[i].size)) throw Error("Suite changed during capture");
  return { digest: digest(serial(manifest)), manifest };
}

/** 🔒️ Captures read-only suite bytes beneath a seven-level root with candidate-source links. */
export async function captureBrowserSuiteV1({ folder, sourceRoot, runtime, signal, profile = "standard" }) {
  signal?.throwIfAborted();
  const candidate = await realpath(sourceRoot);
  if (runtime && (typeof runtime.verify !== "function" || await realpath(runtime.sourceRoot) !== candidate)) throw Error("Suite runtime source differs from candidate");
  const execution = runtime ? await realpath(runtime.root) : candidate;
  await runtime?.verify();
  const links = new Map();
  const inputs = await authored(signal, profile), identity = await browserSuiteIdentityV1({ signal, profile });
  for (const [i, row] of inputs.entries()) if (row.sha256 !== identity.manifest.files[i].sha256 || row.size !== identity.manifest.files[i].size) throw Error("Suite changed during capture");
  const capsule = await mkdtemp(join(resolve(folder), "s-"));
  const root = join(capsule, "a", "b", "c", "d", "e", "f", "g");
  let closed = false;
  const dirs = new Set([capsule, root]);
  async function close() {
    if (closed) return;
    closed = true;
    for (const path of [...dirs].sort((a, b) => a.length - b.length)) await chmod(path, 0o700).catch(() => {});
    await rm(capsule, { recursive: true, force: true });
  }
  try {
    await mkdir(root, { recursive: true });
    for (let d = root; d !== capsule; d = dirname(d)) dirs.add(d);
    for (const name of ["🧰️framework","✏️s","🌎️hub","node_modules"]) {
      signal?.throwIfAborted();
      const resolved = await realpath(join(execution, name));
      links.set(name, resolved);
      await symlink(resolved, join(capsule, name), process.platform === "win32" ? "junction" : "dir");
    }
    for (const row of inputs) {
      signal?.throwIfAborted();
      const path = target(root, row.path), dir = dirname(path);
      if (path.length > 256) throw Error("Suite capsule path exceeds 256 characters: " + row.path);
      await mkdir(dir, { recursive: true }); dirs.add(dir);
      await writeFile(path, row.bytes, { flag: "wx", mode: 0o444, signal });
      await chmod(path, 0o444);
    }
    for (const dir of [...dirs].sort((a, b) => b.length - a.length)) await chmod(dir, 0o555);
    async function verify() {
      signal?.throwIfAborted();
      if (closed) throw Error("Suite capsule is closed");
      await runtime?.verify();
      if (await realpath(execution) !== execution) throw Error("Suite runtime root changed");

      const expected = new Set(identity.manifest.files.map(row => row.path));
      async function walk(dir, relative = "") {
        for (const entry of await readdir(dir, { withFileTypes: true })) {
          const path = relative ? relative + "/" + entry.name : entry.name;
          if (entry.isDirectory()) {
            if (![...expected].some(file => file.startsWith(path + "/"))) throw Error("Unexpected suite directory: " + path);
            await walk(join(dir, entry.name), path);
          } else if (!entry.isFile() || !expected.has(path)) throw Error("Unexpected suite entry: " + path);
        }
      }
      for (const dir of dirs) {
        const info = await lstat(dir);
        if (!info.isDirectory() || info.isSymbolicLink() || (process.platform !== "win32" && (info.mode & 0o222))) throw Error("Suite capsule directory changed: " + dir);
      }
      await walk(root);
      for (const row of identity.manifest.files) {
        const path = target(root, row.path);
        const info = await lstat(path);
        if (!info.isFile() || (process.platform !== "win32" && (info.mode & 0o222))) throw Error("Suite capsule entry is not a read-only file: " + row.path);
        const bytes = await readFile(path, { signal });
        if (bytes.length !== row.size || digest(bytes) !== row.sha256) throw Error("Suite capsule changed: " + row.path);
      }
      for (const name of ["🧰️framework","✏️s","🌎️hub","node_modules"])
        if (!(await lstat(join(capsule, name))).isSymbolicLink() || await realpath(join(capsule, name)) !== links.get(name) || await realpath(join(execution, name)) !== links.get(name)) throw Error("Suite candidate link changed: " + name);
      return true;
    }
    await verify();
    return { root, runtimeRoot: execution, digest: identity.digest, manifest: identity.manifest, verify, close };
  } catch (error) {
    await close();
    throw error;
  }
}
