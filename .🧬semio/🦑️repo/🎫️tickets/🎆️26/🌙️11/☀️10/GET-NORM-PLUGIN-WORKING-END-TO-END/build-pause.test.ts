/** 🧪️ `build-pause.ts`: order, refusal and undo on made-up files; GNU/BSD `patch` is the second opinion on what a patch step writes. */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { sha, verdict, verify } from "./build-pause-verify";
import { changed, ended } from "./finish-commands";

process.env.GIT_CEILING_DIRECTORIES = resolve(tmpdir(), "..");
import { enterRows, lockCrate, main, outcome, lockEdges, patchTouches, perform, appliedSteps, damageMinutes, outsideHeldQueue, removeRows, rewordRows, STEPS, sweepCopies, sequence, undo, type Run, type Step } from "./build-pause";

const one = "--- a/one.txt\n+++ b/one.txt\n@@ -1 +1 @@\n-alt\n+neu\n";
const born = "--- /dev/null\n+++ b/born.txt\n@@ -0,0 +1 @@\n+born\n";
const stale = "--- a/one.txt\n+++ b/one.txt\n@@ -1 +1 @@\n-never\n+there\n";

function made() {
  const scratch = mkdtempSync(join(tmpdir(), "build-pause-test-"));
  const root = join(scratch, "tree");
  mkdirSync(root);
  writeFileSync(join(root, "one.txt"), "alt\n");
  const slots = Object.fromEntries(Object.entries({ one, born, stale }).map(([name, text]) => {
    writeFileSync(join(scratch, `${name}.patch`), text);
    return [`${name}.patch`, join(scratch, `${name}.patch`)];
  }));
  return { root, scratch, slots, go: true } satisfies Run;
}

const step = (name: string, needs: string[] = [], slot = false): Step => ({ id: name, owner: "test", title: name, kind: "patch", file: `${name}.patch`, needs, slot });

test("applies in order, stops at the first refusal and undoes to the start", () => {
  const run = made();
  const states = sequence([step("one"), step("empty", [], true), step("born", ["one"]), step("stale"), { id: "later", owner: "test", title: "later", kind: "manual", note: "" }], run, new Set(), () => {});
  expect(states).toEqual({ one: "ok", empty: "empty slot", born: "ok", stale: "REFUSED" });
  const peer = made();
  spawnSync("patch", ["-p1", "-i", peer.slots["one.patch"]!], { cwd: peer.root });
  expect(readFileSync(join(run.root, "one.txt"), "utf8")).toBe(readFileSync(join(peer.root, "one.txt"), "utf8"));
  expect(undo("all", run).ok).toBe(true);
  expect(readFileSync(join(run.root, "one.txt"), "utf8")).toBe("alt\n");
  expect(existsSync(join(run.root, "born.txt"))).toBe(false);
});

test("a step whose need did not run is blocked, and a file changed since is not undone", () => {
  const run = made();
  expect(sequence([step("born", ["one"])], run, new Set(), () => {})).toEqual({ born: "blocked" });
  sequence([step("one")], run, new Set(), () => {});
  writeFileSync(join(run.root, "one.txt"), "someone else\n");
  expect(undo("one", run).ok).toBe(false);
  expect(patchTouches(run.slots["born.patch"]!)).toEqual(["born.txt"]);
});

test("a tolerant patch leaves out the files whose hunks no longer apply", () => {
  const run = made();
  writeFileSync(join(run.scratch, "stale.patch"), stale + born);
  const lines: string[] = [];
  const states = sequence([{ ...step("stale"), tolerant: true } as Step], run, new Set(), (line) => lines.push(line));
  expect(states).toEqual({ stale: "ok" });
  expect(readFileSync(join(run.root, "one.txt"), "utf8")).toBe("alt\n");
  expect(readFileSync(join(run.root, "born.txt"), "utf8")).toBe("born\n");
  expect(lines[0]).toContain("1 files refused and left out");
});

test("lockEdges adds only the new dependency edges to a package the other lock already has", () => {
  const block = (name: string, deps: string[]) => `name = "${name}"\nversion = "1"\n${deps.length ? `dependencies = [\n${deps.map((dep) => ` "${dep}",`).join("\n")}\n]\n` : ""}\n`;
  const lock = (...blocks: string[]) => `version = 4\n\n[[package]]\n${blocks.join("[[package]]\n")}`;
  const root = lock(block("a", ["b", "c"]), block("b", []), block("c", []));
  expect(lockEdges(root, lock(block("a", ["c"]), block("b", []), block("c", [])), new Set(["b"]))).toBe(root);
  const without = lock(block("a", ["c"]), block("c", []));
  expect(lockEdges(root, without, new Set(["b"]))).toBe(without);
});

test("undo restores a file whose folder the step removed", () => {
  const root = mkdtempSync(join(tmpdir(), "build-pause-test-")), scratch = mkdtempSync(join(tmpdir(), "build-pause-test-"));
  mkdirSync(join(root, "old/inner"), { recursive: true });
  writeFileSync(join(root, "old/inner/file"), "before\n");
  const run: Run = { root, go: true, scratch, slots: {} };
  const step: Step = { id: "move", owner: "x", title: "x", kind: "script", group: "b", touches: () => ["old/inner/file"], write: (at) => (rmSync(join(at.root, "old"), { recursive: true }), { ok: true, output: "" }) };
  expect(perform(step, run, new Set()).state).toBe("ok");
  expect(undo("all", run).ok).toBe(true);
  expect(readFileSync(join(root, "old/inner/file"), "utf8")).toBe("before\n");
});

test("rows enter at their place by id; a second entry changes nothing; a clash, a repeat or a verified row without evidence is refused", () => {
  const row = (id: string, value = 1, status = "unverified") => ({ id, recommended: value, status });
  const text = `${JSON.stringify({ entries: [row("b"), row("d")] }, null, 1)}\n`;
  const entered = enterRows(text, [row("e"), row("a"), row("c")]) as { text: string; added: number };
  expect(entered.added).toBe(3);
  expect(entered.text).toBe(`${JSON.stringify({ entries: ["a", "b", "c", "d", "e"].map((id) => row(id)) }, null, 1)}\n`);
  expect(enterRows(entered.text, [row("c")])).toEqual({ text: entered.text, added: 0 });
  for (const bad of [[row("c", 2)], [row("f"), row("f")], [row("f", 1, "verified")]]) expect(enterRows(entered.text, bad)).toHaveProperty("refused");
  const proven = { ...row("f", 1, "verified"), evidence: "read in the excerpt" };
  expect(enterRows(entered.text, [proven])).toHaveProperty("added", 1);
  expect(enterRows(entered.text, [{ ...proven, evidence: " " }])).toHaveProperty("refused");
});

test("a new table crate is listed in a lock where cargo sorts it, read back by a TOML parser", () => {
  const crate = "semio-s-plugin-norm-ndp";
  const block = (name: string, held: string[]) => `[[package]]\nname = "${name}"\nversion = "0.1.0"\n${held.length ? `dependencies = [\n${held.map((d) => ` "${d}",\n`).join("")}]\n` : ""}\n`;
  const lock = `version = 4\n\n${block(crate, [`${crate}-din4108`, `${crate}-model`])}${block(`${crate}-din4108`, [`${crate}-model`])}${block(`${crate}-model`, [])}${block("zed", [])}`;
  const wired = lockCrate(lockCrate(lock, "vdi3805"), "iso16757");
  const read = (Bun.TOML.parse(wired) as { package: { name: string; dependencies?: string[] }[] }).package;
  const order = read.map((found) => found.name);
  expect(order).toEqual([...order].sort());
  expect(read.find((found) => found.name === crate)!.dependencies).toEqual(["din4108", "iso16757", "model", "vdi3805"].map((key) => `${crate}-${key}`));
  expect(read.find((found) => found.name === `${crate}-vdi3805`)!.dependencies).toEqual([`${crate}-model`]);
  expect(lockCrate(wired, "vdi3805")).toBe(wired);
});

test("a sweep removes unowned rehearsal copies, keeps the newest failed one and every copy of a living process", () => {
  const folder = mkdtempSync(join(tmpdir(), "build-pause-test-")), dead = String(spawnSync("true").pid);
  const copy = (name: string, owner?: string, failed?: number) => {
    mkdirSync(join(folder, name));
    if (owner) writeFileSync(join(folder, name, "owner"), owner);
    if (failed) writeFileSync(join(folder, name, "failed"), ""), utimesSync(join(folder, name, "failed"), failed, failed);
  };
  copy("build-pause-done", dead);
  copy("build-pause-old", dead, 1000);
  copy("build-pause-new", dead, 2000);
  copy("build-pause-running", String(process.pid));
  copy("build-pause-unmarked");
  copy("other", dead);
  expect(sweepCopies(folder).map((path) => path.slice(folder.length + 1)).sort()).toEqual(["build-pause-done", "build-pause-old"]);
  expect(readdirSync(folder).sort()).toEqual(["build-pause-new", "build-pause-running", "build-pause-unmarked", "other"]);
  rmSync(folder, { recursive: true });
});

test("a run that stops early is never complete, and a step that had not finished is undone from the journal", () => {
  const root = mkdtempSync(join(tmpdir(), "build-pause-test-")), scratch = mkdtempSync(join(tmpdir(), "build-pause-test-"));
  writeFileSync(join(root, "file"), "before\n");
  const run: Run = { root, go: true, scratch, slots: {} };
  const step: Step = { id: "cut", owner: "x", title: "x", kind: "script", group: "b", touches: () => ["file", "born"], write: (at) => {
    writeFileSync(join(at.root, "file"), "half\n");
    writeFileSync(join(at.root, "born"), "half\n");
    throw new Error("killed");
  } };
  expect(() => perform(step, run, new Set())).toThrow("killed");
  expect(undo("all", run).output).toBe("undone: cut (had not finished)");
  expect(readFileSync(join(root, "file"), "utf8")).toBe("before\n");
  expect(existsSync(join(root, "born"))).toBe(false);
  expect(outcome([step], {}, new Set(), true)).toEqual({ complete: false, line: "NOT COMPLETE: 1 of 1 steps refused, blocked or not reached: cut" });
  expect(outcome([step], { cut: "ok" }, new Set(), false)).toEqual({ complete: true, line: "all 1 steps rehearsed" });
});

test("🚧️ the collision check names the patch that no longer applies and passes one already in the tree", () => {
  const live = mkdtempSync(join(tmpdir(), "collision-live-")), ticket = mkdtempSync(join(tmpdir(), "collision-ticket-"));
  const diff = (from: string, to: string) => `--- a/one.txt\n+++ b/one.txt\n@@ -1 +1 @@\n-${from}\n+${to}\n`;
  writeFileSync(join(live, "one.txt"), "b\n");
  writeFileSync(join(ticket, "done.patch"), diff("a", "b"));
  writeFileSync(join(ticket, "next.patch"), diff("b", "c"));
  writeFileSync(join(ticket, "stale.patch"), diff("b", "d"));
  writeFileSync(join(ticket, "steps.ts"), `const listed = [\n  patch("done", "o", "done.patch"),\n  patch("next", "o", "next.patch"),\n  patch("stale", "o", "stale.patch"),\n];\n`);
  const ran = spawnSync("/usr/bin/python3", ["-I", "-B", join(import.meta.dirname, "collision-check.py"), `--live=${live}`, `--steps=${join(ticket, "steps.ts")}`], { encoding: "utf8" });
  expect(ran.stdout).toBe("REFUSED stale: error: patch failed: one.txt:1\n");
  expect([ran.status, readFileSync(join(live, "one.txt"), "utf8")]).toEqual([1, "b\n"]);
  writeFileSync(join(ticket, "steps.ts"), `const listed = [\n  rows("cut", "o", "title"),\n  patch("next", "o", "next.patch"),\n  patch("stale", "o", "stale.patch"),\n];\n`);
  mkdirSync(join(ticket, "🗑️generated"));
  writeFileSync(join(ticket, "🗑️generated", "build-pause-written.json"), JSON.stringify({ cut: ["one.txt"] }));
  const after = spawnSync("/usr/bin/python3", ["-I", "-B", join(import.meta.dirname, "collision-check.py"), `--live=${live}`, `--steps=${join(ticket, "steps.ts")}`], { encoding: "utf8" });
  expect([after.status, after.stdout]).toEqual([0, "REFUSED stale: unjudged, after a script step or an unjudged patch on the same files: error: patch failed: one.txt:1\n"]);
  rmSync(live, { recursive: true }), rmSync(ticket, { recursive: true });
});

const installation = (probeExit: number, answer: string) => {
  const home = mkdtempSync(join(tmpdir(), "install-home-")), root = mkdtempSync(join(tmpdir(), "install-root-")), ticket = mkdtempSync(join(tmpdir(), "install-ticket-"));
  const script = (path: string, body: string) => (mkdirSync(join(path, ".."), { recursive: true }), writeFileSync(path, `#!/bin/sh\n${body}\n`, { mode: 0o755 }));
  const store = join(home, ".local/share/semio/repo");
  script(join(store, "g/old/repo"), `echo '{"peakMegabytes":1,"version":1}'`);
  writeFileSync(join(store, "current.json"), '{"generation":"old"}');
  writeFileSync(join(store, "dispatch-native.json"), "{}");
  script(join(home, ".local/bin/repo"), "true");
  script(join(home, "Library/Caches/semio/runtimes/bun/90987a0/bun"), `echo "$@" >> "${ticket}/bun.calls"; echo "APPLY to the live tree; run folder ${ticket}/run; 0 build processes running"`);
  script(join(ticket, "bin/pgrep"), "exit 1");
  script(join(ticket, "bin/df"), "echo; echo 'x x x 99'");
  script(join(ticket, "fresh"), `echo '${answer}'\nexit ${probeExit}`);
  script(join(ticket, "bin/repo"), `[ "$1" = cargo ] && exit 0
new="${root}/.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo"
mkdir -p "$new" "${store}/g/new"; cp "${ticket}/fresh" "$new/repo"
[ "$2" = repo-mcp:install ] && cp "$new/repo" "${store}/g/new/repo" && echo '{"generation":"new"}' > "${store}/current.json"
exit 0`);
  writeFileSync(join(ticket, "install-a.sh"), readFileSync(join(import.meta.dirname, "install-a.sh")));
  const run = (arg: string) => spawnSync("/bin/sh", [join(ticket, "install-a.sh"), arg], { encoding: "utf8", env: { HOME: home, PATH: `${join(ticket, "bin")}:/usr/bin:/bin`, SEMIO_INSTALL_ROOT: root, SEMIO_PROBE_PAUSE: "0" } });
  const active = () => readFileSync(join(store, "current.json"), "utf8").trim();
  return { run, active, calls: () => readFileSync(join(ticket, "bun.calls"), "utf8"), clean: () => [home, root, ticket].forEach((path) => rmSync(path, { recursive: true, force: true })) };
};

test("🔎️ a binary that does not read the compiler partition is never installed and the patches are undone", () => {
  for (const [exit, answer] of [[101, ""], [75, ""], [0, "panicked"]] as const) {
    const made = installation(exit, answer), ran = made.run("--go");
    expect([ran.status, made.active()]).toEqual([1, '{"generation":"old"}']);
    expect(ran.stdout).toContain("STOP nothing installed, the new binary does not read the compiler partition");
    expect(made.calls()).toContain("--undo=all --run=");
    made.clean();
  }
}, 60_000);

test("🔎️ a binary that reads the partition is installed, and --back returns to the kept one", () => {
  const made = installation(0, '{"peakMegabytes":null,"version":1}'), ran = made.run("--go");
  expect([ran.status, made.active()]).toEqual([0, '{"generation":"new"}']);
  expect(made.calls()).not.toContain("--undo");
  expect(made.run("--back").status).toBe(0);
  expect(made.active()).toBe('{"generation":"old"}');
  made.clean();
}, 60_000);

test("🪞️ the source clone refuses a tree too small to be the whole repository", () => {
  const live = mkdtempSync(join(tmpdir(), "clone-live-")), out = join(live, "out"), ticket = join(live, "🧰️framework", "ticket");
  mkdirSync(ticket, { recursive: true });
  writeFileSync(join(ticket, "end-state.py"), readFileSync(join(import.meta.dirname, "end-state.py")));
  spawnSync("git", ["init", "-q"], { cwd: live });
  const ran = spawnSync("/usr/bin/python3", ["-I", "-B", join(ticket, "end-state.py"), out], { encoding: "utf8" });
  expect([ran.status, ran.stderr.includes("REFUSED incomplete clone: 1 of 1 files")]).toEqual([1, true]);
  rmSync(live, { recursive: true });
});

test("🧯️ a whole rehearsal of two made-up steps ends complete, kept applied as an end state or undone", () => {
  const writes = (id: string): Step => ({ id, owner: "o", title: id, kind: "script", group: "b", touches: () => [`made/${id}.txt`], write: ({ root }) => (mkdirSync(join(root, "made"), { recursive: true }), writeFileSync(join(root, `made/${id}.txt`), id), { ok: true, output: "" }) }) as Step;
  const plan = [writes("first"), writes("second")];
  for (const flag of ["--end-state", "--run"]) {
    const folder = mkdtempSync(join(tmpdir(), "two-steps-"));
    mkdirSync(join(folder, "tree"));
    expect(main([`${flag}=${folder}`], plan)).toBe(0);
    expect(existsSync(join(folder, "tree/made/second.txt"))).toBe(flag === "--end-state");
    rmSync(folder, { recursive: true, force: true });
  }
}, 120_000);

test("🧾️ a doubled file is found with both hashes and repaired only when the replica recorded it", () => {
  const root = mkdtempSync(join(tmpdir(), "verify-root-")), scratch = mkdtempSync(join(tmpdir(), "verify-run-"));
  writeFileSync(join(root, "one.txt"), "alt\n"), writeFileSync(join(root, "read.txt"), "context\n");
  const writes: Step = { id: "writes", owner: "o", title: "writes", kind: "script", touches: () => ["one.txt", "read.txt"], write: ({ root }) => (writeFileSync(join(root, "one.txt"), "neu\n"), { ok: true, output: "" }) };
  const since = Date.now() - 1000;
  expect(sequence([writes], { root, go: false, scratch, slots: {} }, new Set(), () => {})).toEqual({ writes: "ok" });
  expect(verify([scratch], root, since).differences).toEqual([]);
  writeFileSync(join(root, "one.txt"), "neu\nneu\n"), writeFileSync(join(root, "read.txt"), "context\ncontext\n");
  const silent = verify([scratch], root, since, true);
  expect(silent.differences.map((one) => [one.path, one.repaired])).toEqual([["one.txt", false], ["read.txt", false]]);
  expect(verdict(silent).ok).toBe(false);
  mkdirSync(join(root, ".cache/f/conflicts"), { recursive: true });
  writeFileSync(join(root, ".cache/f/conflicts/events.jsonl"), ["one.txt", "read.txt"].map((path) => JSON.stringify({ atMs: Date.now(), path, reason: "set" })).join("\n"));
  const repaired = verify([scratch], root, since, true);
  expect(repaired.differences.map((one) => [one.path, one.repaired, one.expected !== one.live])).toEqual([["one.txt", true, true], ["read.txt", true, true]]);
  expect([readFileSync(join(root, "one.txt"), "utf8"), readFileSync(join(root, "read.txt"), "utf8"), verify([scratch], root, since).differences]).toEqual(["neu\n", "context\n", []]);
  writeFileSync(join(root, "one.txt"), "alt\n");
  expect(verify([scratch], root, since, true).differences.map((one) => one.repaired)).toEqual([false]);
  rmSync(root, { recursive: true }), rmSync(scratch, { recursive: true });
});

test("🛰️ a file an old version overwrote between two steps is named even without a replica record", () => {
  const root = mkdtempSync(join(tmpdir(), "stale-root-")), scratch = mkdtempSync(join(tmpdir(), "stale-run-"));
  writeFileSync(join(root, "both.txt"), "old\n"), writeFileSync(join(root, "once.txt"), "old\n");
  const writes = (id: string, names: string[]): Step => ({ id, owner: "o", title: id, kind: "script", touches: () => names, write: ({ root }) => (names.forEach((name) => writeFileSync(join(root, name), `${readFileSync(join(root, name), "utf8")}${id}\n`)), { ok: true, output: "" }) });
  const run = { root, go: false, scratch, slots: {} }, since = Date.now() - 1000;
  sequence([writes("first", ["both.txt", "once.txt"])], run, new Set(), () => {});
  writeFileSync(join(root, "both.txt"), "old\n"), writeFileSync(join(root, "once.txt"), "old\n");
  sequence([writes("second", ["both.txt"])], run, new Set(), () => {});
  const found = verify([scratch], root, since, true);
  expect(found.differences.map((one) => [one.path, one.repaired, one.why.split(",")[0]])).toEqual([["both.txt", false, "changed between the steps first and second"], ["once.txt", false, "back to the content before the pause"]]);
  expect(verdict(found).text).toContain(`expected content: ${join(scratch, "undo/first/1.after")}`);
  rmSync(root, { recursive: true }), rmSync(scratch, { recursive: true });
});

test("🤝️ only the named path with the accepted content passes, and it is never repaired", () => {
  const root = mkdtempSync(join(tmpdir(), "accept-root-")), run = mkdtempSync(join(tmpdir(), "accept-run-")), step = join(run, "undo", "one");
  mkdirSync(step, { recursive: true });
  for (const name of ["one.txt", "two.txt"]) writeFileSync(join(root, name), "foreign\n");
  writeFileSync(join(step, "manifest.json"), JSON.stringify({ order: 1, kept: ["one.txt", "two.txt"].map((path) => ({ path, before: "0".repeat(64), after: "1".repeat(64) })) }));
  const found = verify([run], root, 0, true, new Map([["one.txt", sha(join(root, "one.txt"))!.slice(0, 12)]]));
  expect([found.differences.map((one) => !!one.accepted), verdict(found).ok, readFileSync(join(root, "one.txt"), "utf8")]).toEqual([[true, false], false, "foreign\n"]);
  expect(verdict(verify([run], root, 0, false, new Map(["one.txt", "two.txt"].map((path) => [path, sha(join(root, path))!])))).ok).toBe(true);
  for (const folder of [root, run]) rmSync(folder, { recursive: true, force: true });
});

test("🥈️ the second batch is two groups, norms first, with unique steps whose needs come earlier in the same group", () => {
  expect(new Set(STEPS.map((one) => one.id)).size).toBe(STEPS.length);
  const [norms, tool] = ["c1", "c2"].map((group) => STEPS.filter((one) => one.group === group));
  for (const steps of [norms!, tool!]) expect(steps.flatMap((one, at) => (one.needs ?? []).filter((need) => !steps.slice(0, at).some((earlier) => earlier.id === need)))).toEqual([]);
  expect(STEPS.indexOf(norms!.at(-1)!)).toBeLessThan(STEPS.indexOf(tool![0]!));
  expect(norms!.map((one) => one.id).filter((id) => /document-inputs|picker-branches|need-a-load|complete-examples|^unread|^second-(registry|taxonomy|schema-generate|dsl)/.test(id))).toEqual(["en1995-document-inputs", "en1997-picker-branches", "en1996-rows-that-need-a-load", "complete-examples-en1994", "unread-rows", "second-registry-tables", "second-taxonomy", "second-schema-generate", "second-dsl-index"]);
  expect([norms![0]!.id, norms!.at(-1)!.id, tool!.filter((one) => one.kind === "patch").map((one) => one.id)]).toEqual(["iso16757-detail-dash", "second-freeze", ["second-batch-repo", "front-door-lazy-progress", "second-batch-types", "adjusted-figure-race", "storagekit-probe-kill"]]);
});

test("📒️ a step counts as applied while one of the runs still holds its journal", () => {
  const folder = mkdtempSync(join(tmpdir(), "applied-"));
  mkdirSync(join(folder, "undo", "one"), { recursive: true });
  mkdirSync(join(folder, "undo", "half"), { recursive: true });
  writeFileSync(join(folder, "undo", "one", "manifest.json"), "{}");
  expect([...appliedSteps([folder, join(folder, "none")])]).toEqual(["one"]);
  rmSync(folder, { recursive: true, force: true });
});

test("✏️ registry wording is replaced in the named row only and an unknown row or field is refused", () => {
  const text = JSON.stringify({ entries: [{ id: "a", asWritten: 'old "x"', n: 1 }, { id: "b", asWritten: "keep" }] }, null, 1);
  const ran = rewordRows(text, [{ id: "a", replace: { asWritten: 'new "γ" $& \\ y' } }]) as { text: string };
  expect(JSON.parse(ran.text).entries).toEqual([{ id: "a", asWritten: 'new "γ" $& \\ y', n: 1 }, { id: "b", asWritten: "keep" }]);
  expect([rewordRows(text, [{ id: "c", replace: {} }]), rewordRows(text, [{ id: "a", replace: { evidence: "e" } }])]).toEqual([{ refused: "c is not held exactly once" }, { refused: "a has no text field evidence" }]);
});

test("🗑️ named registry rows leave, every other byte stays, and an unknown row is refused", () => {
  const text = `${JSON.stringify({ entries: ["a", "b", "c"].map((id) => ({ id, n: 1 })) }, null, 1)}\n`;
  for (const gone of ["a", "b", "c"]) expect((removeRows(text, [gone]) as { text: string }).text).toBe(`${JSON.stringify({ entries: ["a", "b", "c"].filter((id) => id !== gone).map((id) => ({ id, n: 1 })) }, null, 1)}\n`);
  expect(removeRows(text, ["d"])).toEqual({ refused: "d is not held exactly once" });
});

test("🕒️ the damage check looks back to the floor at most, never further than its own window", () => {
  const floor = new Date(2026, 11, 23, 14, 40).getTime();
  expect([damageMinutes(240, floor + 30 * 60000), damageMinutes(60, floor + 600 * 60000)]).toEqual(["30.0", "60.0"]);
});

test("⏸️ a held queue and what it started do not count, any other build does", () => {
  const lines = ["10 sh x/norm-queue.sh a", "11 sh x/norm-frozen-build.sh en1990", "13 /t/bin/cargo test", "20 /t/bin/cargo build", "30 sh x/norm-frozen-build.sh en1991"];
  expect(outsideHeldQueue(lines, new Map([[10, 2], [11, 10], [12, 11], [13, 12], [20, 1], [30, 1]]))).toEqual(["20 /t/bin/cargo build", "30 sh x/norm-frozen-build.sh en1991"]);
});

test("🧰️ a command changed exactly the files that appeared, left or were rewritten", () => {
  expect(changed(new Map([["a", "1"], ["b", "1"], ["c", "1"]]), new Map([["a", "1"], ["b", "2"], ["d", "1"]]))).toEqual(["b", "c", "d"]);
});

test("🛑️ a failing check lets the run go on, any other failure and an end from outside stop it", () => {
  expect([["second-schema-index-check", 1], ["second-twins", 1], ["second-twins-check", 143], ["second-twins", 0]].map(([step, status]) => ended(step as string, status as number, null).stops)).toEqual([false, true, true, false]);
  expect(ended("second-twins", null, "SIGKILL").line).toStartWith("ENDED from outside (SIGKILL");
});
