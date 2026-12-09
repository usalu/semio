/** 🧪️ TypeScript oracle of the native Cargo lock ensure: dumps what `ensureCargoLockV1` and its helpers do for fixed inputs into the vectors the Rust tests equal.
 * Run: node --experimental-transform-types lanes-lock-oracle.ts
 */
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";

const framework = join(import.meta.dirname, "../../../../../../../🧰️framework");
const lock = await import(join(framework, "🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts"));
const native = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🔒️lock/🧪️tests/🧫️fixtures/🔣️.json");

const outputs = [
  "error: cannot update the lock file /x/Cargo.lock because --locked was passed to prevent this",
  "error: cannot create the lock file /x/Cargo.lock because --locked was passed",
  "error: the lock file /w/Cargo.lock needs to be updated but --locked was passed",
  "the lock file\n/w needs to be updated",
  "lock file  needs to be updated",
  "lock file needs to be updated",
  "lock file x needs to be updatedd",
  "error: no matching package named `axum` found\nlocation searched: crates.io index",
  "error: no matching package named `` found",
  "error: no matching package named `a` b` found\nno matching package named `c` found",
  "error: no matching package named `multi\nline` found",
  "error: failed to select a version for the requirement `tokio = \"^9\"`",
  "error: failed to select a version for the requirement `serde-1.0 x`",
  "error: failed to select a version for the requirement ``",
  "error: failed to select a version for `foo`\n  candidate versions",
  "error: failed to select a version for `foo",
  "searched package name: `bar`\nperhaps a crate was updated",
  "error: failed to get `baz` as a dependency of package `a`",
  "error: failed to get `baz` as a dependency\nerror: no matching package named `late` found",
  "error: something else",
  "",
  "error: failed to get `x` as a dependency\n\nCaused by:\n  failed to read `/w/x/Cargo.toml`\n\nCaused by:\n  No such file or directory (os error 2)\n",
  "failed to read `C:\\w\\x\\Cargo.toml`\n\nCaused by:\n  The system cannot find the path specified. (os error 3)",
  "failed to read `/w/x/Cargo.toml`\n\nCaused by:\n  Permission denied (os error 13)",
  "failed to read `/w/x/Cargo.toml`\nCaused by:\n  nothing (os error 2)",
  "failed to read `/w/x/Cargo.toml`Caused by: gone (os error 2)",
  "failed to read `Cargo.toml`\n\nCaused by:\n  gone (os error 2)",
  "failed to read `/w/x/Cargo.lock`\n\nCaused by:\n  gone (os error 2)",
  "failed to read `/w/a/Cargo.toml`\n\nCaused by:\n  Permission denied (os error 13)\nfailed to read `/w/b/Cargo.toml`\n\nCaused by:\n  gone (os error 2)",
  "failed to read `/w/x/Cargo.toml`\n\nCaused by:\n\n  gone (os error 2)",
  "failed to read `/w/x/Cargo.toml`\n\nCaused by:\n  gone\n(os error 2)",
];
const classify = outputs.map((text) => ({ text, stale: lock.cargoLockStaleOutputV1(text), crate: lock.cargoLockMissingCrateV1(text), pathManifest: lock.cargoLockMissingPathManifestV1(text) }));

const row = (name: string, source?: string, extra = "") => "[[package]]\nname = \"" + name + "\"\nversion = \"0.1.0\"\n" + (source ? "source = \"" + source + "\"\n" : "") + extra + "\n";
const crates = "registry+https://github.com/rust-lang/crates.io-index", head = "version = 3\n\n";
const locks = [
  head + row("a") + row("serde", crates),
  head + row("a") + row("serde", crates) + row("a", undefined, "dependencies = []\n") + row("serde", crates) + row("b"),
  head + row("z") + row("z") + row("é") + row("é"),
  "# comment\nversion = 3\n\n[[package]]\nname = \"a\"\nversion = \"1\"\n\n[[package]]\nname = \"a\"\nversion = \"1\"\n",
  "[[package]]\r\nname = \"a\"\r\nversion = \"1\"\r\n\r\n[[package]]\r\nname = \"a\"\r\nversion = \"1\"\r\n",
  "",
  "version = 3\n",
  head + row("a", crates) + row("a", crates) + row("a", crates),
  head + row("n") + "[[package]]x\nname = \"n\"\n",
];
const dedup = locks.map((input) => ({ input, ...lock.cargoLockDeduplicatedV1(input) }));

const receiptKeys = [["/w", "/w/Cargo.toml"], ["/w/./x/", "/w/a/../b/Cargo.toml"], ["/w/🧰️x", "/w/🧰️x/y/Cargo.toml"], ["/a\"b\\c", "/a/\u0001"]];
const receipts = receiptKeys.map(([root, manifest]) => ({ root, manifest, path: lock.cargoLockReceiptPathV1("/r", root, manifest) }));

const trees = [
  {
    name: "workspace with members, path dependencies outside, target tables, patch and configuration",
    files: {
      "ws/Cargo.toml": "[workspace]\nmembers = [\"a\", \"b\"]\n[workspace.dependencies]\nfar = { path = \"../far\" }\n[patch.crates-io]\nplug = { path = \"plug\" }\n",
      "ws/a/Cargo.toml": "[package]\nname = \"a\"\nversion = \"0.1.0\"\n[dependencies]\nb = { path = \"../b\" }\n[dev-dependencies]\nd = { path = \"../d\" }\n[target.'cfg(unix)'.build-dependencies]\nt = { path = \"../t\" }\n[target.'cfg(windows)'.dependencies]\nw = { path = \"../w\" }\n",
      "ws/b/Cargo.toml": "[package]\nname = \"b\"\nversion = \"0.1.0\"\n",
      "ws/d/Cargo.toml": "[package]\nname = \"d\"\nversion = \"0.1.0\"\n",
      "ws/t/Cargo.toml": "[package]\nname = \"t\"\nversion = \"0.1.0\"\n",
      "ws/plug/Cargo.toml": "[package]\nname = \"plug\"\nversion = \"0.1.0\"\n",
      "far/Cargo.toml": "[package]\nname = \"far\"\nversion = \"0.1.0\"\n[dependencies]\nfarther = { path = \"farther\" }\n",
      "far/farther/Cargo.toml": "[package]\nname = \"farther\"\nversion = \"0.1.0\"\n",
      "ws/.cargo/config.toml": "[build]\njobs = 2\n",
      "ws/rust-toolchain.toml": "[toolchain]\nchannel = \"stable\"\n",
      "ws/rust-toolchain": "stable\n",
    },
    root: "ws",
    members: ["ws/a/Cargo.toml"],
  },
  {
    name: "a standalone crate below a workspace root is owned by it and a broken manifest reads as empty",
    files: {
      "Cargo.toml": "[workspace]\nmembers = [\"m\"]\n",
      "m/Cargo.toml": "[package]\nname = \"m\"\n[dependencies]\nbroken = { path = \"../x\" }\n",
      "x/Cargo.toml": "this is [not toml",
      "m/n/Cargo.toml": "[package]\nname = \"n\"\n",
    },
    root: ".",
    members: ["m/Cargo.toml", "m/n/Cargo.toml", "missing/Cargo.toml"],
  },
];
const manifestVectors = trees.map((tree) => {
  const base = mkdtempSync(join(tmpdir(), "lock-oracle-"));
  try {
    for (const [name, body] of Object.entries(tree.files)) { mkdirSync(dirname(join(base, name)), { recursive: true }); writeFileSync(join(base, name), body); }
    const found: string[] = lock.cargoLockManifestsV1(join(base, tree.root), tree.members.map((member) => join(base, member)));
    return { name: tree.name, files: tree.files, root: tree.root, members: tree.members, manifests: found.map((path) => relative(base, path).split("\\").join("/")) };
  } finally { rmSync(base, { recursive: true, force: true }); }
});

type Step = { status: number | null; stdout?: string; stderr?: string };
const scripts = [
  { name: "the locate step is interrupted", offline: true, force: true, immutable: false, steps: [{ status: null }] },
  { name: "a current lock is proven by the first probe", offline: true, force: true, immutable: false, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: 0 }] },
  { name: "a stale lock is refreshed offline", offline: true, force: true, immutable: false, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: 101, stderr: "error: cannot update the lock file /original/Cargo.lock because --locked was passed" }, { status: 0 }, { status: 0 }] },
  { name: "a first probe killed by a signal is refused as interrupted", offline: true, force: true, immutable: false, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: null, stderr: "error: killed" }] },
  { name: "a crate missing offline is refused naming it", offline: true, force: true, immutable: false, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: 101, stderr: "error: cannot update the lock file" }, { status: 101, stderr: "error: no matching package named `nosuchcrate-xyz` found" }] },
  { name: "a crate missing with a network grant is fetched online once", offline: false, force: true, immutable: false, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: 101, stderr: "error: cannot update the lock file" }, { status: 101, stderr: "error: no matching package named `fetch-me` found" }, { status: 0 }, { status: 0 }] },
  { name: "an online update that fails is refused naming the crate", offline: false, force: true, immutable: false, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: 101, stderr: "error: cannot update the lock file" }, { status: 101, stderr: "error: no matching package named `fetch-me` found" }, { status: 101, stderr: "error: failed to get `other` as a dependency" }] },
  { name: "a missing path manifest never goes online", offline: false, force: true, immutable: false, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: 101, stderr: "error: cannot update the lock file" }, { status: 101, stderr: "error: failed to get `x` as a dependency\n\nCaused by:\n  failed to read `/w/x/Cargo.toml`\n\nCaused by:\n  No such file or directory (os error 2)\n" }] },
  { name: "an update that fails without naming a crate is refused as failed", offline: false, force: true, immutable: false, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: 101, stderr: "error: cannot update the lock file" }, { status: 101, stderr: "error: weird\n" }] },
  { name: "the verification after an update fails", offline: true, force: true, immutable: false, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: 101, stderr: "error: cannot update the lock file" }, { status: 0 }, { status: 101, stderr: "error: failed to select a version for `late`\n" }] },
  { name: "an immutable lock only probes", offline: true, force: true, immutable: true, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: 0 }, { status: 0, stdout: "{\"packages\":[]}" }] },
  { name: "an immutable lock that lags is refused", offline: true, force: true, immutable: true, steps: [{ status: 0, stdout: "/original/Cargo.toml\n" }, { status: 101, stderr: "error: cannot update the lock file" }] },
  { name: "a locate without output falls back to the manifest", offline: true, force: true, immutable: false, steps: [{ status: 0, stdout: "  \n" }, { status: 0 }] },
] as const;

async function script(row: (typeof scripts)[number], language: "en" | "de") {
  const calls: string[][] = [], lines: string[] = [], queue = [...row.steps] as Step[];
  const port = {
    async run(args: readonly string[]) { calls.push([...args]); const step = queue.shift() ?? { status: 0 }; return { status: step.status, stdout: step.stdout ?? "", stderr: step.stderr ?? "" }; },
    async tryHold() { return { release() {} }; },
    async pause() {},
    report(line: string) { lines.push(line); },
  };
  const manifest = "/original/Cargo.toml";
  try {
    const outcome = await lock.ensureCargoLockV1({ workspaceRoot: "/original", manifest, receiptDirectory: null, language, offline: row.offline, force: row.force, immutable: row.immutable }, port);
    return { calls, lines, outcome };
  } catch (error: any) {
    return { calls, lines, refused: { crate: error.crate, en: error.texts.en, de: error.texts.de, diagnostic: summary(error.diagnostic) } };
  }
}
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const summary = (d: any) => ({ version: d.version, status: d.status, truncated: d.truncated, stderrChars: [...d.stderr].length, stderrSha: sha(d.stderr), stdoutChars: [...d.stdout].length, stdoutSha: sha(d.stdout) });
const ensure = [];
for (const row of scripts) ensure.push({ name: row.name, offline: row.offline, force: row.force, immutable: row.immutable, steps: row.steps, en: await script(row, "en"), de: await script(row, "de") });

const receiptDirectory = mkdtempSync(join(tmpdir(), "lock-oracle-receipt-"));
const receipt = await (async () => {
  const base = mkdtempSync(join(tmpdir(), "lock-oracle-ws-"));
  try {
    const files = { "Cargo.toml": "[workspace]\nmembers = [\"a\"]\n", "a/Cargo.toml": "[package]\nname = \"a\"\nversion = \"0.1.0\"\n[dependencies]\nb = { path = \"../b\" }\n", "b/Cargo.toml": "[package]\nname = \"b\"\n", "Cargo.lock": "version = 3\n", ".cargo/config.toml": "[build]\n" };
    for (const [name, body] of Object.entries(files)) { mkdirSync(dirname(join(base, name)), { recursive: true }); writeFileSync(join(base, name), body); }
    const calls: string[][] = [];
    const port = {
      async run(args: readonly string[]) {
        calls.push(args.map((arg) => arg.split(base).join("<root>")));
        if (args[0] === "locate-project") return { status: 0, stdout: join(base, "Cargo.toml") + "\n", stderr: "" };
        if (args[0] === "metadata") return { status: 0, stdout: JSON.stringify({ packages: [{ manifest_path: join(base, "a/Cargo.toml") }] }), stderr: "" };
        return { status: 0, stdout: "", stderr: "" };
      },
      async tryHold() { return { release() {} }; }, async pause() {}, report() {},
    };
    const request = { workspaceRoot: base, manifest: join(base, "a/Cargo.toml"), receiptDirectory, language: "en" as const, offline: true, force: false };
    const first = await lock.ensureCargoLockV1(request, port), path = lock.cargoLockReceiptPathV1(receiptDirectory, base, join(base, "a/Cargo.toml"));
    const written = JSON.parse(readFileSync(path, "utf8"));
    const normalised = JSON.parse(JSON.stringify(written).split(base).join("<root>"));
    const current = lock.cargoLockReceiptCurrentV1(path);
    const second = await lock.ensureCargoLockV1(request, port);
    writeFileSync(join(base, "b/Cargo.toml"), "[package]\nname = \"b\"\nversion = \"9\"\n");
    const after = lock.cargoLockReceiptCurrentV1(path);
    return { files, first, second, calls, receipt: normalised, current, afterEdit: after, secondCalls: calls.length };
  } finally { rmSync(base, { recursive: true, force: true }); rmSync(receiptDirectory, { recursive: true, force: true }); }
})();

const diagnostics = JSON.parse(readFileSync(join(framework, "🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧪️tests/🧫️fixtures/🧾️diagnostic.json"), "utf8"));
const diagnosticVectors = [];
for (const item of diagnostics.cases) {
  const stderr = item.stderr.repeat(item.repeat), stdout = item.stdout.repeat(item.repeat);
  const queue = [{ status: 0, stdout: "/original/Cargo.toml\n", stderr: "" }, { status: item.status, stdout, stderr }];
  const port = { async run() { return queue.shift() ?? { status: item.status, stdout, stderr }; }, async tryHold() { return { release() {} }; }, async pause() {}, report() {} };
  const failure: any = await lock.ensureCargoLockV1({ workspaceRoot: "/original", manifest: "/original/Cargo.toml", receiptDirectory: null, language: "en", offline: false, force: true }, port).then(() => null, (error: unknown) => error);
  diagnosticVectors.push({ name: item.name, diagnostic: summary(failure.diagnostic), enSha: sha(failure.texts.en), deSha: sha(failure.texts.de) });
}

const schemaPath = join(framework, "🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧬️schema/🔣️.json");
void schemaPath; void readdirSync;
writeFileSync(native, JSON.stringify({ version: 1, classify, dedup, receipts, manifests: manifestVectors, ensure, receipt, diagnostics: diagnosticVectors }, null, 1) + "\n");
console.log("lock vectors written", native);
