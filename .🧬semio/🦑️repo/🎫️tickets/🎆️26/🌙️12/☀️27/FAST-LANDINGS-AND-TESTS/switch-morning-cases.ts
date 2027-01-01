/** 🧯️ The deliberate cases of the day of the switch, each in a checkout of its own in a temporary folder (own `.git`, own machine origin and store, switch `asked` for that origin, three tiny crates and a TypeScript pair), driven through the real `repo land change` command, the real adapters and the real wish loop. Nothing is read from or written to the shared journal, no crate or path of the repository is named.
 * The worker is a stand-in that answers from the case (it runs without the fleet), except in `good` and `broken` without `--dry`: there the laid source goes to a real worker by `cargo carried`, with this checkout for the transport alone, since a foreign root has no scheduler, no credential and no worker records. `--stage=<name>[,<name>]` takes the texts from those stages over live, the first that has a file giving it.
 * The gate's own texts run from a copy in a temporary folder (everything else is imported from live), where the carried run, the checkout gate and the gate's clocks are swapped. A publish that is given no worker runs with shortened clocks (wait 30 s instead of 10 minutes), every other with the real ones; `--full-clocks` keeps them all. Every retry of the wish loop is a process of its own, as in the role.
 *
 * SEMIO_TRIAL_AVOID=g1-m03,g1-m07 names machines a real case must not use.
 *
 * usage: nice -n 10 bun switch-day-cases.ts [--dry] [--stage=<name>[,<name>]] [--case=<name>] [--full-clocks]   exit 0: every case as expected
 * @see ./day-of-the-switch.md */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { dirname, join, posix, resolve } from "node:path";

const live = resolve(import.meta.dir, "../../../../../../.."), M = "🧰️framework/🛍️products/🦑️repo/🔨️modules", CG = `${M}/🤝️shared-worktree/🧩️change-group`, B = `${M}/📚️library/🏗️build`;
const argument = (name: string): string | undefined => process.argv.find((word) => word.startsWith(`--${name}=`))?.slice(name.length + 3);
const dry = process.argv.includes("--dry"), stage = argument("stage"), full = process.argv.includes("--full-clocks");
const CASES = ["good", "broken", "unfit-lock-before", "lock-broken-by-set", "edited-after-publish", "forgotten", "no-worker", "replaced-meanwhile", "member-refused", "refused-and-replaced", "command-killed", "list-line-missing", "member-without-manifest", "named-source-left-behind", "named-source-in-a-folder-left-behind"] as const;
type Case = (typeof CASES)[number];
const AVOID = (process.env.SEMIO_TRIAL_AVOID ?? "").split(",").filter(name => /^g1-m\d\d$/u.test(name));
const ORIGIN = "trial-m1", OTHER = "trial-m2", AUTHOR = "trial-author", SHORT = { deadlineMs: 30_000, retryMs: 1000, watchMs: 200 };

const materialize = (): string => {
  const texts = realpathSync(mkdtempSync(join(tmpdir(), "semio-trial-texts-"))), staged = (stage?.split(",") ?? []).map((name) => join(homedir(), ".local/share/semio", name, "tree"));
  if (staged.some((folder) => !existsSync(folder))) throw Error("no such stage: " + stage);
  const sourceOf = (path: string): string | undefined => [...staged.map((folder) => join(folder, path)), join(live, path)].find((found) => existsSync(found));
  const own = (path: string): boolean => path.startsWith(CG + "/") || staged.some((folder) => existsSync(join(folder, path)));
  const client = `${B}/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts`, offload = "trial-checkout-gate.ts";
  const swap: Record<string, [string, string][]> = {
    [`${CG}/🚦️gate/🚚️carried/🟦️.ts`]: [["export async function gateCargoRunV1(", "export const gateCargoRunV1=(ask)=>globalThis.__trialCargo(ask,realCargoRunV1);\nasync function realCargoRunV1("]],
    [`${CG}/🚦️gate/🟦️.ts`]: [["Object.freeze(schema.definitions.GatePolicy.const)", "Object.freeze({...schema.definitions.GatePolicy.const,...globalThis.__trialClocks})"]],
  };
  writeFileSync(join(texts, offload), `export * from ${JSON.stringify(join(live, client))};\nexport const offloadCheckoutTestV1=(input)=>globalThis.__trialOffload(input);\n`);
  const todo = ["✍️change/🟦️.ts", "✍️change/📮️request/🟦️.ts", "🔌️adapters/🟦️.ts", "🛡️guard/🟦️.ts", "🛡️guard/🎚️switch/🟦️.ts", "🟦️.ts", "🚦️gate/🟦️.ts"].map((path) => `${CG}/${path}`), seen = new Set(todo), left = new Set(Object.keys(swap));
  while (todo.length) {
    const path = todo.pop()!, source = sourceOf(path);
    if (!source) throw Error("the texts lack " + path);
    let text = readFileSync(source, "utf8");
    for (const [from, to] of swap[path] ?? []) {
      if (!text.includes(from)) throw Error(`the line to swap is gone from ${path}: ${from}`);
      text = text.replace(from, to);
    }
    left.delete(path);
    if (/\.(?:ts|mjs|js|mts|tsx)$/u.test(path)) text = text.replace(/((?:\bfrom\s*|\bimport\s*\(\s*|^\s*import\s+)["'])(\.\.?\/[^"']+)(["'])/gmu, (whole, head: string, specifier: string, tail: string) => {
      const next = posix.normalize(posix.join(posix.dirname(path), specifier));
      if (next === client) return head + join(texts, offload) + tail;
      if (!sourceOf(next)) return whole;
      if (!own(next)) return head + join(live, next) + tail;
      if (!seen.has(next)) { seen.add(next); todo.push(next); }
      return whole;
    });
    mkdirSync(dirname(join(texts, path)), { recursive: true });
    writeFileSync(join(texts, path), text);
  }
  if (left.size) throw Error("the texts do not import " + [...left].join(" "));
  return texts;
};

const block = (name: string, needs: string[] = []): string => `[[package]]\nname = "${name}"\nversion = "0.1.0"\n${needs.length ? "dependencies = [\n" + needs.map((need) => ` "${need}",\n`).join("") + "]\n" : ""}\n`;
const lock = (beta: string[]): string => "version = 4\n\n" + block("trial-alpha") + block("trial-beta", beta) + block("trial-gamma");
const manifest = (name: string, needs = ""): string => `[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n${needs && "\n[dependencies]\n" + needs}`;
const ALPHA = "pub fn alpha() -> u32 { 1 }\n", NEEDS = 'trial-alpha = { path = "../alpha" }\n';
const write = (root: string, path: string, text: string): void => { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); };

const checkout = (beta: string[]): { root: string; store: string } => {
  const base = realpathSync(mkdtempSync(join(tmpdir(), "semio-trial-"))), root = join(base, "tree"), store = join(base, "store");
  mkdirSync(join(store, "v1", "origins", ORIGIN, "segments"), { recursive: true });
  mkdirSync(join(store, "v1", "blobs"), { recursive: true });
  const files: Record<string, string> = {
    ".gitignore": ".cache/\ntarget/\n", "Cargo.toml": '[workspace]\nresolver = "2"\nmembers = ["alpha", "beta", "gamma"]\n', "Cargo.lock": lock(beta),
    "alpha/Cargo.toml": manifest("trial-alpha"), "alpha/src/lib.rs": ALPHA, "beta/Cargo.toml": manifest("trial-beta", NEEDS), "beta/src/lib.rs": "pub fn beta() -> u32 { trial_alpha::alpha() }\n",
    "gamma/Cargo.toml": manifest("trial-gamma"), "gamma/src/lib.rs": "pub fn gamma() {}\n", "pair/one.ts": "export const one = 1;\n", "pair/two.ts": 'import { one } from "./one.ts";\nexport const two = one + one;\n',
    [`${CG}/🛡️guard/🔣️.json`]: JSON.stringify({ mode: "asked", machines: [ORIGIN] }) + "\n",
    ".cache/f/machine.json": JSON.stringify({ originId: ORIGIN, storeRoot: store }) + "\n",
  };
  for (const [path, text] of Object.entries(files)) write(root, path, text);
  const git = (...words: string[]) => { const ran = spawnSync("git", ["-C", root, "-c", "user.name=trial", "-c", "user.email=trial@invalid", "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false", ...words], { encoding: "utf8", env: Object.fromEntries(Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_"))) }); if (ran.status !== 0) throw Error("trial git: " + ran.stderr); };
  git("init", "-q"); git("add", "-A"); git("commit", "-qm", "trial");
  return { root, store };
};

type Worker = "pass" | "fail" | "none" | "hang" | "real";
const standIn = async (texts: string, worker: Worker, asked: unknown[], clocks: object): Promise<void> => {
  const global = globalThis as any;
  global.__trialClocks = clocks;
  global.__trialOffload = async () => worker === "none" ? { kind: "local", reason: "no-idle-machine", detail: "stand-in", submitted: false } : worker === "hang" ? new Promise(() => {}) : { kind: "done", origin: "trial-worker", result: { kind: "typecheck", exitCode: 0, tail: "typecheck: passed, 1 files (0 importers), 0 errors elsewhere not counted, 1 s\n" }, exitCode: 0, stderr: "", streamed: false, seconds: 1 };
  global.__trialCargo = async (ask: any, real: any) => {
    asked.push({ packages: ask.packages, source: ask.source, libraries: ask.libraries, carried: spawnSync("find", [".", "-type", "f"], { cwd: ask.source, encoding: "utf8" }).stdout.split("\n").filter(Boolean).sort() });
    if (worker === "none") return { kind: "fault", code: "unavailable", detail: "stand-in: no worker has room" };
    if (worker === "hang") return new Promise(() => {});
    if (worker === "real") {
      const transport = await import(join(live, B, "🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts")), { SEMIO_FLEET_ORIGIN: _, ...environment } = process.env;
      return real({ ...ask, root: live, environment: { ...environment, SEMIO_WORKSPACE_ROOT: live, SEMIO_FLEET_RUN_FALLBACK: "off" }, avoid: [...ask.avoid, "g1-server", ...AVOID], onOutput: (text: string) => process.stderr.write(text) }, transport.runRemoteOperationV1);
    }
    const artifacts = ask.packages.map((name: string) => `{"reason":"compiler-artifact","package_id":"path+file:///t#${name}@0.1.0"}`).join("\n");
    return worker === "pass" ? { kind: "ran", worker: "trial-worker", exitCode: 0, log: artifacts + "\n", seconds: 1 }
      : { kind: "ran", worker: "trial-worker", exitCode: 101, log: "error[E0308]: mismatched types\n --> alpha/src/extra.rs:1:28\n\nerror: could not compile `trial-alpha` (lib) due to 1 previous error\n", seconds: 1 };
  };
};

const wiring = async (texts: string, root: string) => {
  process.env.SEMIO_FLEET_ORIGIN = ORIGIN;
  const load = (path: string): Promise<any> => import(join(texts, CG, path));
  const command = await load("✍️change/🟦️.ts"), wish = await load("✍️change/📮️request/🟦️.ts"), adapters = await load("🔌️adapters/🟦️.ts"), groups = await load("🟦️.ts");
  const { journal } = adapters.guardPortsV1(root, ORIGIN);
  const run = async (words: string[], now?: () => number): Promise<{ code: number; lines: string[] }> => command.runChangeCommandV1({ root, cwd: root, words, language: "en", environment: { SEMIO_AGENT_ID: AUTHOR }, journal, ...words[0] === "release" ? { reason: "trial" } : {}, ...now ? { now } : {} });
  return { run, wish, groups, journal };
};

const inner = async (name: Case, texts: string): Promise<void> => {
  const verb = argument("child");
  if (verb) {
    const root = argument("root")!, asked: unknown[] = [];
    await standIn(texts, argument("worker") as Worker, asked, full || argument("worker") !== "none" ? {} : SHORT);
    const outcome = await (await wiring(texts, root)).run(["publish"]);
    process.stdout.write("@" + JSON.stringify({ ...outcome, asked }) + "\n");
    process.exit(0);
  }
  const started = performance.now(), compiles = !dry && (name === "good" || name === "broken");
  const { root, store } = checkout(name === "unfit-lock-before" ? [] : ["trial-alpha"]), asked: any[] = [], told: string[] = [];
  const passing: Worker = compiles ? "real" : "pass", failing: Worker = compiles ? "real" : "fail";
  let worker: Worker = passing;
  const use = async (next: Worker) => { worker = next; await standIn(texts, next, asked, {}); };
  await use(name === "broken" ? failing : passing);
  const { run, wish, groups } = await wiring(texts, root);
  const open = () => groups.openGroupsV1(groups.groupEventsV1(root)), own = () => open()[0];
  const child = (next: Worker) => Bun.spawn([process.execPath, import.meta.path, `--case=${name}`, "--inner", `--texts=${texts}`, `--child=publish`, `--root=${root}`, `--worker=${next}`, ...dry ? ["--dry"] : [], ...stage ? [`--stage=${stage}`] : [], ...full ? ["--full-clocks"] : []], { stdout: "pipe", stderr: "inherit" });
  const published = async (process_: ReturnType<typeof child>) => { const text = await new Response(process_.stdout).text(); await process_.exited; const line = text.split("\n").find((row) => row.startsWith("@")); return line ? JSON.parse(line.slice(1)) as { code: number; lines: string[] } : { code: -1, lines: [text.slice(-300)] }; };
  const look = async (now: number) => {
    for (const group of wish.changesDueV1(root, now)) await wish.retryChangeV1(root, group.group, { now: () => now, publish: () => published(child(worker)), tell: async (_author: string, text: { en: string }) => { told.push(text.en); return true; } });
  };
  const newFile = async (body: string) => { const begun = await run(["begin", "alpha/src/lib.rs", "alpha/src/extra.rs"]); if (begun.code !== 0) throw Error("begin: " + begun.lines.join(" | ")); write(root, "alpha/src/extra.rs", body); write(root, "alpha/src/lib.rs", ALPHA + "mod extra;\n"); };
  const edits = async (files: Record<string, string>) => { const begun = await run(["begin", ...Object.keys(files)]); if (begun.code !== 0) throw Error("begin: " + begun.lines.join(" | ")); for (const [path, text] of Object.entries(files)) write(root, path, text); };
  const edit = async (path: string, text: string) => { const begun = await run(["begin", path]); if (begun.code !== 0) throw Error("begin: " + begun.lines.join(" | ")); write(root, path, text); };
  const good = "#[allow(dead_code)]\npub fn extra() -> u32 { 2 }\n", bad = '#[allow(dead_code)]\npub fn extra() -> u32 { "two" }\n';
  let expected = "", seen = "", ok = false, outcome: { code: number; lines: string[] } = { code: -1, lines: [] };
  const said = () => outcome.lines.join(" | ");

  if (name === "good") {
    expected = "exit 0, the set left, one carried check of the crate and its dependent";
    await newFile(good); outcome = await run(["publish"]);
    ok = outcome.code === 0 && !open().length && asked.length === 1; seen = `exit ${outcome.code}, ${open().length} held, checks ${JSON.stringify(asked.map((row) => row.packages))}`;
  } else if (name === "broken") {
    expected = "exit 1 with file, line and code; the set stays; no wish is left for the loop";
    await newFile(bad); outcome = await run(["publish"]);
    const due = wish.changesDueV1(root).length;
    ok = outcome.code === 1 && /extra\.rs/.test(said()) && /E0308/.test(said()) && /line \d+/.test(said()) && open().length === 1 && !wish.readChangeWishV1(root, own().group) && due === 0;
    seen = `exit ${outcome.code}: ${said()}; due for the loop ${due}`;
  } else if (name === "unfit-lock-before") {
    expected = "exit 1; the lock and its workspace named; no word of a build that fails; the set stays; no worker asked";
    await edit("alpha/src/lib.rs", ALPHA + "pub fn more() {}\n"); outcome = await run(["publish"]);
    ok = outcome.code === 1 && /Cargo\.lock/.test(said()) && /workspace/.test(said()) && !/breaks the build|does not build/.test(said()) && open().length === 1 && !asked.length;
    seen = `exit ${outcome.code}: ${said()}; checks ${asked.length}`;
  } else if (name === "lock-broken-by-set") {
    expected = "exit 1; the manifest and the missing line named; no worker asked";
    await edit("beta/Cargo.toml", manifest("trial-beta", NEEDS + 'trial-gamma = { path = "../gamma" }\n')); outcome = await run(["publish"]);
    ok = outcome.code === 1 && /beta\/Cargo\.toml/.test(said()) && /"trial-gamma" in the dependencies of trial-beta/.test(said()) && open().length === 1 && !asked.length;
    seen = `exit ${outcome.code}: ${said()}; checks ${asked.length}`;
  } else if (name === "list-line-missing") {
    expected = "exit 1; the crate and the missing line of the list named; the set stays (puzzle 5d, 1 January, 08:54)";
    await edits({ "beta/Cargo.toml": manifest("trial-beta", NEEDS + "trial-gamma = { workspace = true }\n"), "Cargo.lock": lock(["trial-alpha", "trial-gamma"]) }); outcome = await run(["publish"]);
    ok = outcome.code === 1 && /trial-gamma/.test(said()) && /workspace/.test(said()) && open().length === 1;
    seen = `exit ${outcome.code}: ${said()}; checks ${asked.length}, carried to the worker ${JSON.stringify(asked[0]?.carried)}`;
  } else if (name === "member-without-manifest") {
    expected = "exit 1; the member without a manifest named; the set stays (drawing's PDF writer, 1 January, 07:56)";
    write(root, "delta/src/lib.rs", "pub fn delta() {}\n"); write(root, "delta/Cargo.toml", manifest("trial-delta"));
    await edits({ "Cargo.toml": '[workspace]\nresolver = "2"\nmembers = ["alpha", "beta", "gamma", "delta"]\n', "Cargo.lock": lock(["trial-alpha"]).replace(block("trial-gamma"), block("trial-delta") + block("trial-gamma")) }); outcome = await run(["publish"]);
    ok = outcome.code === 1 && /delta/.test(said()) && open().length === 1;
    seen = `exit ${outcome.code}: ${said()}; checks ${asked.length}`;
  } else if (name === "named-source-left-behind" || name === "named-source-in-a-folder-left-behind") {
    const folder = name !== "named-source-left-behind";
    expected = "exit 1; the source that is named and not in the set named; the set stays (acoustic and energy, 1 January)";
    write(root, folder ? "alpha/src/deep/buffer.rs" : "alpha/src/buffer.rs", "pub fn buffer() {}\n"); await edit("alpha/src/lib.rs", ALPHA + (folder ? '#[path = "deep/buffer.rs"]\nmod buffer;\n' : "mod buffer;\n")); outcome = await run(["publish"]);
    ok = outcome.code === 1 && /buffer/.test(said()) && open().length === 1;
    seen = `exit ${outcome.code}: ${said()}; checks ${asked.length}, carried to the worker ${JSON.stringify(asked[0]?.carried)}`;
  } else if (name === "edited-after-publish") {
    expected = "not sent while no worker answers; after an edit one message and still held; a new publish leaves";
    await newFile(good); outcome = await published(child("none"));
    const held = open().length;
    write(root, "alpha/src/extra.rs", good + "pub fn later() {}\n");
    await use("pass"); await look(Date.now()); await look(Date.now() + 1000);
    const still = open().length, again = await run(["publish"]);
    ok = held === 1 && still === 1 && told.length === 1 && /edit|changed/i.test(told[0]!) && again.code === 0 && !open().length;
    seen = `held ${held}, then ${still}; told ${JSON.stringify(told)}; new publish exit ${again.code}, ${open().length} held`;
  } else if (name === "forgotten") {
    expected = "nothing for the notice time: one message, exactly one; the set stays";
    await newFile(good);
    const later = Date.now() + 16 * 60_000;
    await look(Date.now()); const early = told.length;
    await look(later); await look(later + 60_000);
    ok = early === 0 && told.length === 1 && open().length === 1; seen = `before ${early}, after ${told.length} message(s): ${JSON.stringify(told)}; ${open().length} held`;
  } else if (name === "no-worker") {
    expected = "publish returns within the gate's wait; the set stays; one message while it waits; it leaves when a worker is back";
    await newFile(good);
    const asked0 = performance.now(); outcome = await published(child("none")); const returned = (performance.now() - asked0) / 1000, held = open().length;
    await use("none"); const late = Date.now() + 11 * 60_000; await look(late); const afterWait = told.length;
    await use("pass"); await look(late + 60_000);
    ok = held === 1 && returned <= (full ? 620 : 90) && afterWait === 1 && !open().length && told.length === 2;
    seen = `returned after ${returned.toFixed(1)} s (gate wait ${full ? 600 : SHORT.deadlineMs / 1000} s), held ${held}; told ${JSON.stringify(told)}; ${open().length} held at the end`;
  } else if (name === "replaced-meanwhile") {
    expected = "held with the file named; the own text is kept, also after the set is released by hand";
    await newFile(good); await published(child("none"));
    const mine = createHash("sha256").update(readFileSync(join(root, "alpha/src/lib.rs"))).digest("hex"), group = own().group;
    const theirs = ALPHA + "pub fn theirs() {}\n", sha = createHash("sha256").update(theirs).digest("hex");
    write(store, `v1/blobs/${sha.slice(0, 2)}/${sha}`, theirs);
    write(store, `v1/origins/${OTHER}/segments/000000000001.jsonl`, JSON.stringify({ version: 1, hlc: `${Date.now()}-000000-${OTHER}`, operation: "put", path: "alpha/src/lib.rs", sha256: sha, bytes: theirs.length, executable: false, base: createHash("sha256").update(ALPHA).digest("hex") }) + "\n");
    write(root, "alpha/src/lib.rs", theirs);
    await use("pass"); outcome = await run(["publish"]);
    const recorded = groups.groupContentV1(root, group).get("alpha/src/lib.rs") === mine, kept = existsSync(join(root, ".cache/f/groups", group, "content", mine));
    const released = await run(["release"]), survives = [join(root, ".cache/f/groups", group, "content", mine), join(root, ".cache/f/groups/kept", group, "alpha/src/lib.rs")].some((path) => existsSync(path) && createHash("sha256").update(readFileSync(path)).digest("hex") === mine);
    ok = outcome.code === 1 && /alpha\/src\/lib\.rs/.test(said()) && kept && recorded && survives && released.lines.some((line) => line.startsWith("alpha/src/lib.rs: ") && line.includes(".cache/f/groups/kept/"));
    seen = `exit ${outcome.code}: ${said()}; own text saved ${kept}, still recorded as own ${recorded}; release exit ${released.code}; own text still there after it ${survives}`;
  } else if (name === "member-refused") {
    expected = "one member refused by the sync: the whole set stays";
    await newFile(good);
    const sha = createHash("sha256").update(readFileSync(join(root, "alpha/src/extra.rs"))).digest("hex");
    write(store, "v1/origins/trial-server/courier-verdicts.json", JSON.stringify({ rows: [{ path: "alpha/src/extra.rs", sha256: sha, verdict: "refused" }] }));
    outcome = await run(["publish"]);
    ok = outcome.code !== 0 && /alpha\/src\/extra\.rs/.test(said()) && /refused/.test(said()) && open().length === 1; seen = `exit ${outcome.code}: ${said()}; ${open().length} held`;
  } else if (name === "refused-and-replaced") {
    expected = "one member refused and another replaced: held; the release by hand keeps the own text byte for byte and names where";
    await newFile(good);
    const mine = readFileSync(join(root, "alpha/src/lib.rs")), group = own().group;
    write(store, "v1/origins/trial-server/courier-verdicts.json", JSON.stringify({ rows: [{ path: "alpha/src/extra.rs", sha256: createHash("sha256").update(readFileSync(join(root, "alpha/src/extra.rs"))).digest("hex"), verdict: "refused" }] }));
    const first = await run(["publish"]), heldFirst = open().length;
    const theirs = ALPHA + "pub fn theirs() {}\n", sha = createHash("sha256").update(theirs).digest("hex");
    write(store, `v1/blobs/${sha.slice(0, 2)}/${sha}`, theirs);
    write(store, `v1/origins/${OTHER}/segments/000000000001.jsonl`, JSON.stringify({ version: 1, hlc: `${Date.now()}-000000-${OTHER}`, operation: "put", path: "alpha/src/lib.rs", sha256: sha, bytes: theirs.length, executable: false, base: createHash("sha256").update(ALPHA).digest("hex") }) + "\n");
    write(root, "alpha/src/lib.rs", theirs);
    await run(["publish"]);
    outcome = await run(["release"]);
    const place = `.cache/f/groups/kept/${group}/alpha/src/lib.rs`, same = existsSync(join(root, place)) && Buffer.compare(readFileSync(join(root, place)), mine) === 0;
    ok = first.code !== 0 && heldFirst === 1 && same && outcome.lines.some((line) => line.startsWith("alpha/src/lib.rs: ") && line.includes(place));
    seen = `first publish exit ${first.code}, ${heldFirst} held; release exit ${outcome.code}: ${said()}; own text byte for byte ${same}`;
  } else {
    expected = "publish killed while the worker works: the loop takes the wish over and the set leaves";
    await newFile(good);
    const running = child("hang"), file = () => join(root, ".cache/f/groups", own()?.group ?? "-", "publish.json"), until = Date.now() + 120_000;
    while (!existsSync(file()) && Date.now() < until) await Bun.sleep(100);
    const wished = existsSync(file());
    await Bun.sleep(1000); running.kill("SIGKILL"); await running.exited;
    await use("pass");
    const controller = new AbortController();
    await wish.runChangeWishesV1(root, controller.signal, (line: string) => told.push(line), async (group: string) => { await wish.retryChangeV1(root, group, { publish: () => published(child("pass")), tell: async (_author: string, text: { en: string }) => { told.push(text.en); return true; } }); controller.abort(); }, 100);
    ok = wished && !open().length && told.length === 1; seen = `wish before the kill ${wished}; ${open().length} held after the loop; told ${JSON.stringify(told)}`;
  }
  process.stdout.write("#" + JSON.stringify({ case: name, ok, expected, seen: seen.replaceAll(root, "<trial>"), exit: outcome.code, seconds: Math.round((performance.now() - started) / 100) / 10, worker: compiles ? "real" : "stand-in", peakMiB: Math.round(process.resourceUsage().maxRSS / (process.resourceUsage().maxRSS > 1 << 24 ? 1 << 20 : 1 << 10)) }) + "\n");
  rmSync(dirname(root), { recursive: true, force: true });
  process.exit(0);
};

const chosen = argument("case") as Case | undefined;
if (chosen && !CASES.includes(chosen)) { process.stderr.write("cases: " + CASES.join(" ") + "\n"); process.exit(2); }
if (process.argv.includes("--inner")) await inner(chosen!, argument("texts")!);
else {
  const texts = materialize(), results: any[] = [];
  for (const name of chosen ? [chosen] : CASES) {
    const ran = spawnSync(process.execPath, [import.meta.path, `--case=${name}`, "--inner", `--texts=${texts}`, ...dry ? ["--dry"] : [], ...stage ? [`--stage=${stage}`] : [], ...full ? ["--full-clocks"] : []], { encoding: "utf8", timeout: 1_500_000, maxBuffer: 1 << 26 });
    const line = ran.stdout?.split("\n").find((row) => row.startsWith("#"));
    const row = line ? JSON.parse(line.slice(1)) : { case: name, ok: false, expected: "a result", seen: `no result, exit ${ran.status}: ${(ran.stderr ?? "").slice(-1200)}`, exit: ran.status, seconds: 0 };
    results.push(row);
    process.stdout.write(`${row.ok ? "as expected" : "DIFFERS    "}  ${row.case}  ${row.seconds} s  exit ${row.exit}${row.peakMiB ? `  ${row.peakMiB} MiB` : ""}  expected: ${row.expected}  |  seen: ${row.seen}\n`);
  }
  rmSync(texts, { recursive: true, force: true });
  mkdirSync(join(import.meta.dir, "🗑️generated"), { recursive: true });
  writeFileSync(join(import.meta.dir, "🗑️generated", `switch-day-cases${dry ? "-dry" : ""}${chosen ? "-" + chosen : ""}.json`), JSON.stringify({ dry, stage: stage ?? null, clocks: full ? "full" : "shortened in stand-in cases", results }, null, 1));
  process.exit(results.every((row) => row.ok) ? 0 : 1);
}
