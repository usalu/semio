import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, mkdir, mkdtemp, open, readFile, realpath, rm, statfs, writeFile } from "node:fs/promises";
import { basename, dirname, join, relative, sep } from "node:path";
import { observeInstallerMemberV1, installerObservationRetryV1 } from "./installer-archive-observe.ts";
import { fileURLToPath, pathToFileURL } from "node:url";
import { StringDecoder } from "node:string_decoder";

const [run, digest, snapshotArg, toolchainArg, holderRun] = process.argv.slice(2);
const runId = /^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/u;
if (!runId.test(run ?? "") || !runId.test(holderRun ?? "") || holderRun === run ||
    !/^[a-f0-9]{64}$/u.test(digest ?? "") || !snapshotArg || !toolchainArg || process.argv.length !== 7) {
  throw new Error("Provide the producer run, source digest, held cut root, target library directory and source holder run");
}
const workspace = await realpath(process.cwd());
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
const source = await realpath(snapshotArg);
const at = (path: string) => pathToFileURL(join(source, path)).href;
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules";
const library = repo + "/📚️library";
const processRoot = "🧰️framework/🔨️modules/🏃️process";
const manifest = repo + "/⌨️cli/📦️packages/🦀️rust/Cargo.toml";
const installer = repo + "/💻️client/🔌️mcp/📥️installation/🧬️generation/📦️packages/🦀️rust/Cargo.toml";
const hash = (bytes: string | Uint8Array) => createHash("sha256").update(bytes).digest("hex");
function assert(condition: unknown, detail: string): asserts condition { if (!condition) throw new Error(detail); }
assert(await realpath(generated) === generated, "Physical ticket output root required");
const toolchain = await realpath(toolchainArg);
assert(toolchain === toolchainArg && basename(toolchain) === "lib", "Physical pinned Rust target library directory required");

assert(source === snapshotArg && basename(source) === digest.slice(0, 12), "Exact source root required");
const [{createBuildBootstrapCapabilitiesV1}, {createScriptProcessEnvelope, createIssuedResourceControlV1, withScriptProcessEnvelope},
  {compilerProductToolchainDigestV1, compilerProductKeyV1}, {sleepV1}, {stageVerifiedArtifactsV1}] = await Promise.all([
  import(at(library + "/🏗️build/📥️caller/📤️child/🟦️.ts")),
  import(at(processRoot + "/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")),
  import(at(library + "/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🎯️product/🟦️.ts")),
  import(at(library + "/⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts")),
  import(at(processRoot + "/📦️artifacts/📤️publication/🟦️.ts")),
]);
const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_TOOL: "semio" };
const capabilities = await createBuildBootstrapCapabilitiesV1(workspace, ["repo", "run", "repo-mcp:build:release"], env);
const envelope = createScriptProcessEnvelope({
  version: 1, owner: "qualification:installer-archive-custody", maximumElapsedMilliseconds: 7_200_000,
}, capabilities, Date.now());
const abort = new AbortController();
const stop = () => abort.abort(new Error("Installer archive custody cancelled"));
process.once("SIGINT", stop);
process.once("SIGTERM", stop);

type Artifact = { manifest_path: string; target: { name: string }; filenames: string[]; executable?: string };
try {
  await withScriptProcessEnvelope(envelope, async invocation => {
    const control = createIssuedResourceControlV1(invocation, "qualification:installer-archive-custody", 0, abort.signal);
    const key = await compilerProductKeyV1({
      version: 1, root: workspace, manifest: join(source, manifest), mode: "release", command: "build",
      producer: "artifact", toolchain: compilerProductToolchainDigestV1(workspace), arguments: ["--bins"],
    }, control);
    const cache = join(workspace, ".cache", "b", "r", "m", "u");
    const id = "q" + key.slice(0, 6);
    const lane = join(cache, "l", id);
    const build = join(lane, "release", "build");
    const report = join(workspace, ".cache", "f", "runs", run);
    const check = () => control.signal.throwIfAborted();
    const holder = join(workspace, ".cache", "f", "runs", holderRun);
    assert(await realpath(report) === report && await realpath(holder) === holder, "Actual owner record directories required");
    const maximumRecordBytes = 2 * 1024 * 1024;
    const maximumMemberBytes = 64 * 1024 * 1024;
    const maximumClosureBytes = 256 * 1024 * 1024;
    const decode = (bytes: Uint8Array) => new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    const observe = async (path: string, maximumBytes: number = maximumRecordBytes, expected?: string, destination?: string) => {
      const began = performance.now();
      for (;;) {
        try {
          return await observeInstallerMemberV1(path, maximumBytes, control.signal, expected, destination);
        } catch (error) {
          const code = (error as NodeJS.ErrnoException).code;
          check();
          if (!installerObservationRetryV1(code, performance.now() - began)) throw error;
          await sleepV1(100, control.signal);
        }
      }
    };
    const jsonAt = async (path: string) => {
      const row = await observe(path);
      return { value: JSON.parse(decode(row.bytes)), sha256: row.claim.sha256 };
    };
    const sourceProof = async () => {
      const state = (await jsonAt(join(holder, "run.json"))).value;
      assert(state.id === holderRun && state.state === "running", "Exact source holder is not running");
      const lines = decode((await observe(join(holder, "output.log"))).bytes).split("\n");
      const cuts = lines.filter(line => line.startsWith('{"kind":"semio-private-frozen-cut",')).map(line => JSON.parse(line));
      assert(cuts.length === 1 && cuts[0].sha256 === digest && cuts[0].retained === source,
        "Source holder did not declare the exact retained cut");
      const row = await jsonAt(join(source, ".snapshot.json"));
      assert(row.value.version === 1 && row.value.digest === digest, "Held snapshot identity changed");
      return row.sha256;
    };
    const sourceSeal = await sourceProof();

    const within = (root: string, path: string) => {
      const child = relative(root, path);
      return !!child && !child.startsWith(".." + sep) && child !== ".." && !child.startsWith(sep);
    };
    const physical = async (path: string) => {
      check();
      const f = await lstat(path);
      assert(f.isFile() && !f.isSymbolicLink() && await realpath(path) === path, "Physical file required: " + path);
      return f;
    };
    let offset = 0, pending = "";
    const decoder = new StringDecoder("utf8");
    let installRow: Artifact | undefined;
    let logIdentity: string | undefined;
    const takeLog = async () => {
      const path = join(report, "output.log");
      assert(await realpath(path) === path, "Physical producer log required");
      const log = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
      try {
        const opened = await log.stat();
        const named = await lstat(path);
        assert(opened.isFile() && named.isFile() && opened.dev === named.dev && opened.ino === named.ino,
          "Producer log changed while opening");
        const identity = opened.dev + ":" + opened.ino;
        logIdentity ??= identity;
        const size = opened.size;
        assert(logIdentity === identity && size >= offset && size <= 64 * 1024 * 1024,
          "Producer log changed during archive observation");
        while (offset < size) {
          const chunk = Buffer.alloc(Math.min(size - offset, 128 * 1024));
          const { bytesRead } = await log.read(chunk, 0, chunk.length, offset);
          assert(bytesRead > 0, "Producer log ended unexpectedly");
          offset += bytesRead;
          const lines = (pending + decoder.write(chunk.subarray(0, bytesRead))).split("\n");
          pending = lines.pop()!;
          for (const line of lines) {
            if (!line.startsWith('{"reason":"compiler-artifact"')) continue;
            const candidate = JSON.parse(line) as Artifact;
            if (candidate.manifest_path === join(source, installer) &&
                candidate.target.name === "semio_framework_repo_installation") installRow = candidate;
          }
        }
        const settled = await lstat(path);
        assert(settled.isFile() && settled.dev === opened.dev && settled.ino === opened.ino && settled.size >= size,
          "Producer log changed while reading");
      } finally { await log.close(); }
    };
    let noticed = 0;
    for (;;) {
      check();
      const state = (await jsonAt(join(report, "run.json"))).value;
      assert(state.id === run && state.state === "running", "Exact producer is no longer running");
      if (Date.now() - noticed > 60_000) {
        console.log("Waiting for exact Cargo installer metadata before capturing the live lane");
        noticed = Date.now();
      }
      await takeLog();
      if (installRow) break;
      await sleepV1(2000, control.signal);
    }

    assert(installRow, "Installation artifact missing");
    const laneIdentity = async () => {
      const row = await lstat(lane, { bigint: true });
      assert(row.isDirectory() && await realpath(lane) === lane, "Physical product lane required");
      return row.dev + ":" + row.ino;
    };
    const laneSeal = await laneIdentity();
    const productPath = join(lane, "product.json");
    const product = await jsonAt(productPath);
    assert(product.value.version === 1 && product.value.key === key, "The product lane key changed");
    let scratch: string | undefined;
    let retained = false;
    try {
      const entries = new Map<string, string>();
      const ambiguous = new Set<string>();
      for (const path of new Bun.Glob("*/*/out/lib*").scanSync({cwd: build, absolute: true, onlyFiles: true})) {
        if (!/\.(?:rmeta|dylib|so|dll)$/u.test(path)) continue;
        const name = basename(path).replace(/^lib/, "").replace(/\.[^.]+$/, "");
        const previous = entries.get(name);
        if (!previous || path.endsWith(".rmeta")) {
          if (previous?.endsWith(".rmeta") && previous !== path) ambiguous.add(name);
          else entries.set(name, path);
        }
      }
      const rootMeta = installRow.filenames.find(path => path.endsWith(".rmeta"));
      assert(rootMeta && within(build, rootMeta), "The terminal installation metadata escaped its correct lane");
      const rootArchive = rootMeta.replace(/\.rmeta$/u, ".rlib");
      assert(installRow.filenames.includes(rootArchive), "The exact terminal installation archive is missing");
      const free = await statfs(generated);
      const maximumCopyBytes = Math.min(maximumClosureBytes, Math.floor(free.bsize * free.bavail / 4));
      assert(maximumCopyBytes > 0, "Private archive output does not fit the measured volume");
      scratch = await mkdtemp(join(generated, "ia-"));
      const target = join(scratch, "files");
      const input = join(scratch, "i");
      await mkdir(input, { mode: 0o700 });
      const files = new Map<string, string>(), expected = new Map<string, string>();
      const origins = new Map<string, string>();
      let totalBytes = 0;
      const add = async (origin: string, expectedDigest?: string, maximumBytes = maximumRecordBytes) => {
        const name = basename(origin);
        assert(within(build, origin) && join(target, name).length <= 256, "Artifact path escaped the bounded lane");
        const prior = origins.get(name);
        if (prior !== undefined) {
          assert(prior === origin && (expectedDigest === undefined || expected.get(name) === expectedDigest),
            "Artifact output facts collided");
          return;
        }
        const path = join(input, name);
        const row = await observe(origin, Math.min(maximumBytes, maximumCopyBytes - totalBytes), expectedDigest, path);
        totalBytes += row.claim.byteLength;
        origins.set(name, origin);
        files.set(name, path);
        expected.set(name, row.claim.sha256);
        return row.bytes;
      };
      const dependencies = async (path: string, svh?: string) => {
        const name = path + ".semio-deps";
        const bytes = await add(name);
        const row = JSON.parse(bytes ? decode(bytes) : await readFile(files.get(basename(name))!, "utf8"));
        assert(row.version === 1 && /^[a-f0-9]{32}$/u.test(row.svh) &&
          (svh === undefined || row.svh === svh) && Array.isArray(row.dependencies) &&
          row.dependencies.every((value: unknown) => Array.isArray(value) && value.length === 2 &&
            /^[a-zA-Z0-9_]+-[a-f0-9]+$/u.test(value[0]) && /^[a-f0-9]{32}$/u.test(value[1])),
          "Closed compiler dependency list and matching embedded identity required");
        return row.dependencies as [string, string][];
      };
      const direct = (await dependencies(rootMeta)).filter(([key]) =>
        ["semio_framework_hash", "semio_framework_schema_validator", "serde_json"].some(name => key.startsWith(name + "-")));
      assert(direct.length === 3 && new Set(direct.map(([key]) => key)).size === 3,
        "The precise installer link dependencies are incomplete");
      const addOutput = async (artifact: string) => {
        const sidecar = artifact + ".semio-key";
        const bytes = await add(sidecar);
        const evidence = JSON.parse(bytes ? decode(bytes) : await readFile(files.get(basename(sidecar))!, "utf8"));
        assert(evidence.version === 1 && /^[a-f0-9]{64}$/u.test(evidence.sha256), "Compiler output digest is unavailable");
        await add(artifact, evidence.sha256, maximumMemberBytes);
      };
      const queue = [...direct];
      const seen = new Map<string, string>();
      const system = new Set<string>();
      while (queue.length) {
        const [unit, svh] = queue.pop()!;
        const prior = seen.get(unit);
        if (prior !== undefined) {
          assert(prior === svh, "The compiler supplied conflicting dependency identities");
          continue;
        }
        seen.set(unit, svh);
        assert(seen.size <= 256, "The installer dependency closure exceeds its bound");
        const meta = entries.get(unit);
        if (!meta) {
          const possible = [".rmeta", ".rlib", ".dylib", ".so", ".dll"];
          const available = await Promise.all(possible.map(async extension => {
            const path = join(toolchain, "lib" + unit + extension);
            try { return (await physical(path)).size > 0; }
            catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return false; throw error; }
          }));
          assert(available.some(Boolean), "The exact compiler dependency is missing: " + unit);
          system.add(unit);
          continue;
        }
        assert(!ambiguous.has(unit), "The exact compiler dependency is ambiguous: " + unit);
        await addOutput(meta);
        if (meta.endsWith(".rmeta")) await addOutput(meta.replace(/\.rmeta$/u, ".rlib"));
        if (meta.endsWith(".rmeta") || await Bun.file(meta + ".semio-deps").exists()) {
          queue.push(...await dependencies(meta, svh));
        }
      }
      await addOutput(rootMeta);
      await addOutput(rootArchive);
      const finalState = (await jsonAt(join(report, "run.json"))).value;
      assert(finalState.id === run && finalState.state === "running" &&
        await sourceProof() === sourceSeal && await laneIdentity() === laneSeal &&
        (await jsonAt(productPath)).sha256 === product.sha256, "Compiler archive source authority changed");
      const leases = join(scratch, "l");
      await stageVerifiedArtifactsV1(target, "qualification:exact-installer-archives", files, expected, {
        leaseDirectory: leases, control,
      });
      await rm(input, { recursive: true, force: true });
      const evidence = {
        version: 1, producer: run, holder: holderRun, sourceDigest: digest, source, product: key, installation: basename(rootMeta),
        direct: direct.map(([key]) => key).sort(), system: [...system].sort(), toolchain, files: Object.fromEntries(expected), bytes: totalBytes,
      };
      const encoded = JSON.stringify(evidence) + "\n";
      await writeFile(join(scratch, "evidence.json"), encoded, { flag: "wx", mode: 0o600 });
      retained = true;
      console.log(JSON.stringify({ kind: "private-install-archive-custody", root: scratch, sha256: hash(encoded),
        files: files.size, bytes: totalBytes, source: digest, producer: run }));
    } finally {
      if (scratch && !retained) await rm(scratch, { recursive: true, force: true });
    }
  });
} finally {
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
}
