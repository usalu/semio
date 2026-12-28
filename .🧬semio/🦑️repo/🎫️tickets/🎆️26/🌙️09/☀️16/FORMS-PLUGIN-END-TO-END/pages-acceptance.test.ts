/** 🧪️ Runs the acceptance boundary against the repository's static-site fixture. */
import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, readdir, rm, utimes, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { createHash } from "node:crypto";
import { JSDOM } from "jsdom";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import cases from "./pages-acceptance.json" with { type: "json" };
import { discoverJourneys, formsPreviewJourneyEnvironment, requirePassedJourneys, stageAcceptedPages, waitForFormsNativeRun, waitForFormsNativeRunFile, formsNativeRunSelection, formsPublicationEvidence } from "./publish-forms.ts";
import routes from "./pages-origin.json" with { type: "json" };
import discovery from "./pages-journeys-report.json" with { type: "json" };

test("final staging requires both full build and native evidence; dry run remains available", () => {
  const id = "20261227T012345678Z-123-abc";
  for (const [dry, build, native, accepted] of [[false, undefined, undefined, false], [false, id, undefined, false], [false, undefined, {id}, false], [false, id, {id}, true], [true, undefined, undefined, true]] as const) {
    const invoke = () => formsPublicationEvidence(dry, build, native);
    if (accepted) expect(invoke).not.toThrow(); else expect(invoke).toThrow("Full build and native evidence required");
  }
});

test("the direct coordinator refuses staging before waiting for owners", async () => {
  const id = "20261227T012345678Z-123-abc";
  const child = Bun.spawn([process.execPath, join(import.meta.dir, "current-forms-release.ts"), id, id, id, id, id], { stdout: "pipe", stderr: "pipe" });
  const [code, error] = await Promise.all([child.exited, new Response(child.stderr).text()]);
  expect(code).not.toBe(0);
  expect(error).toContain("Build with --build-only, then stage with --publish-after");
});

test("the publication command refuses missing evidence before accessing the checkout", async () => {
  const id = "20261227T012345678Z-123-abc";
  for (const args of [[], ["--build-run", id], ["--native-run", id]]) {
    const child = Bun.spawn([process.execPath, join(import.meta.dir, "publish-forms.ts"), ...args, "/missing-checkout"], { stdout: "pipe", stderr: "pipe" });
    const [code, error] = await Promise.all([child.exited, new Response(child.stderr).text()]);
    expect(code).not.toBe(0);
    expect(error).toContain("Full build and native evidence required");
  }
});

test("acceptance ignores inherited journey route and published-origin overrides", () => {
  for (const row of routes) {
    const env = formsPreviewJourneyEnvironment(row.origin, { FORMS_JOURNEY_PATH: row.inherited, PLAY_E2E_RELEASE_ORIGINS: '{"https://example.com":"http://other"}' });
    expect(new URL(env.FORMS_JOURNEY_PATH!, env.PLAYWRIGHT_BASE_URL).origin).toBe(new URL(row.origin).origin);
    const page = new JSDOM(`<a href="${env.FORMS_JOURNEY_PATH}"></a>`, { url: env.PLAYWRIGHT_BASE_URL });
    try { expect(new URL(page.window.document.querySelector("a")!.href).origin).toBe(row.origin); } finally { page.window.close(); }
    expect(env.PLAY_E2E_RELEASE_ORIGINS).toBe("{}");
  }
  expect(() => formsPreviewJourneyEnvironment("https://example.com/path", {})).toThrow("Exact preview origin");
});

test("publication requires every discovered journey to have actually passed", () => {
  const cases = discovery.suites[0]!.suites[0]!.specs;
  const clean = cases.map(spec => ({
    ...spec, tests: spec.tests.map(entry => ({ ...entry, status: "expected", results: [{ status: "passed" }] })),
  }));
  const outcome = (specs = clean) => ({
    errors: [], suites: [{ specs }], stats: { expected: specs.length, skipped: 0, unexpected: 0, flaky: 0 },
  });
  const required = discoverJourneys(discovery);
  expect(requirePassedJourneys(outcome(), required)).toBe(2);
  for (const field of ["skipped", "unexpected", "flaky"]) {
    const result = outcome();
    expect(() => requirePassedJourneys({ ...result, stats: { ...result.stats, [field]: 1 } }, required)).toThrow("Forms browser journeys");
  }
  expect(() => requirePassedJourneys({ ...outcome(), errors: [{ message: "worker failed" }] }, required)).toThrow("Forms browser journeys");
  expect(() => requirePassedJourneys(outcome(clean.slice(0, 1)), required)).toThrow("Forms browser journeys");
  expect(() => requirePassedJourneys(outcome([clean[0]!, { ...clean[1]!, id: "different-spec" }]), required)).toThrow("Forms browser journeys");
  const expectedFailure = { ...clean[1]!, tests: [{ projectId: "chromium", expectedStatus: "failed", status: "expected", results: [{ status: "failed" }] }] };
  expect(() => requirePassedJourneys(outcome([clean[0]!, expectedFailure]), required)).toThrow("Forms browser journeys");
  expect(() => requirePassedJourneys(outcome([clean[0]!, clean[0]!]), required)).toThrow("Forms browser journeys");
});

const formsManifest = "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/📦️packages/🦀️rust/Cargo.toml";
const nativeNames = ["mirror::answering::tests::resource_choice_pages_match_the_carrier_budget", "viewer::forms::component::walkthrough::tests::resource_choice_chunks_follow_rendered_page_sizes"];

async function nativeEvidence(work: string, id: string) {
  const generated = join(work, "generated"), capture = join(generated, "forms-native-capture.json"), receiptPath = capture + ".receipt.json";
  const run = join(work, ".cache", "f", "runs", id), manifest = resolve(work, formsManifest);
  const command = ["test", "--locked", "--manifest-path", formsManifest, "--workspace", "--lib"];
  const provenance = { schema: "semio.cargo.provenance-receipt/v1", manifest: resolve(work, "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.toml"), cwd: work, args: command, status: 0, cancelled: false };
  const bytes = JSON.stringify(provenance);
  const evidence = { schema: "semio.cargo.capture/v1", version: 1, command, sourceRoot: work, exit: {status:0,signal:null,capacity:"none"}, observation: {version:1,units:2,buildScripts:0}, graph: {version:1,workspaceRoot:dirname(dirname(dirname(manifest))),units:[],roots:[]}, diagnostics: {errors:0,warnings:0,refusedUnits:0,rows:[],truncated:false}, receipt:{path:receiptPath,sha256:createHash("sha256").update(bytes).digest("hex")} };
  const log = [
    "     Running unittests src/lib.rs (/tmp/semio_s_artifact_forms_forms_diff-0123456789abcdef)",
    "test " + nativeNames[0] + " ... ok",
    "     Running unittests src/lib.rs (/tmp/semio_s_artifact_forms_forms_viewer-0123456789abcdef)",
    "test " + nativeNames[1] + " ... ok",
    "Cargo capture written to " + capture + ": 2 unit(s), exit 0 / Cargo-Erfassung fertig",
  ].join("\n");
  const subset = "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any";
  const sources = [".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/forms-native.ts",formsManifest, "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.toml", "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock",
    ...["✍️answering/🖼️render/🦀️.rs", "✍️answering/🧪️tests/🦀️.rs", "✍️answering/🧪️tests/🧫️fixtures/🖼️multiple-resources.json", "👁️viewer/🚶️walkthrough/🦀️.rs", "👁️viewer/🚶️walkthrough/🧪️tests/🦀️.rs", "👁️viewer/🎭️modes/👁️view/🪟️windows/▶️try/🦀️.rs"].map(path=>subset+"/"+path)];
  for (const source of sources) { const file=join(work,source); await mkdir(dirname(file),{recursive:true}); await writeFile(file,"fixture"); await utimes(file,1,1); }
  const startedAtMs = Date.now() - 1000, finishedAtMs = Date.now() + 1000;
  const row = {id,state:"finished",exitCode:0,startedAtMs,finishedAtMs,command:"repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/forms-native.ts"};
  await mkdir(run,{recursive:true}); await mkdir(generated,{recursive:true});
  await writeFile(receiptPath,bytes); await writeFile(capture,JSON.stringify(evidence)); await writeFile(join(run,"run.json"),JSON.stringify(row)); await writeFile(join(run,"output.log"),log);
  return {generated,capture,receiptPath,run,row,evidence,log,provenance};
}

test("native gate requires current workspace capture and both actual passing harnesses", async () => {
  const generated = join(import.meta.dir, "🗑️generated"); await mkdir(generated,{recursive:true});
  const work = await mkdtemp(join(generated,"n-")), id = "20261227T012345678Z-123-abc", signal = new AbortController().signal;
  try {
    const e = await nativeEvidence(work,id);
    await waitForFormsNativeRun(work,id,signal,e.generated);
    await writeFile(join(e.generated,"id.txt"),id+"\n");
    await waitForFormsNativeRunFile(work,e.generated,"id.txt",signal);
    for (const [label, change] of [
      ["unrelated command", {command:"repo tools exec bun -- test unrelated"}],
      ["wrong run", {id:"20261227T012345678Z-321-def"}],
      ["failure", {state:"failed",exitCode:1}],
      ["missing time", {startedAtMs:undefined}],
    ] as const) {
      await writeFile(join(e.run,"run.json"),JSON.stringify({...e.row,...change}));
      await expect(waitForFormsNativeRun(work,id,signal,e.generated)).rejects.toThrow();
    }
    await writeFile(join(e.run,"run.json"),JSON.stringify(e.row));
    for (const bad of [
      {...e.evidence,command:["test","--locked","--manifest-path",formsManifest,"--workspace","--lib","unrelated"]},
      {...e.evidence,sourceRoot:join(work,"other")},
      {...e.evidence,graph:{...e.evidence.graph,workspaceRoot:join(work,"other")}},
      {...e.evidence,exit:{status:0,signal:null,capacity:"not-run"}},
      {...e.evidence,receipt:{...e.evidence.receipt,sha256:"0".repeat(64)}},
    ]) { await writeFile(e.capture,JSON.stringify(bad)); await expect(waitForFormsNativeRun(work,id,signal,e.generated)).rejects.toThrow(); }
    await writeFile(e.capture,JSON.stringify(e.evidence));
    for (const log of [e.log.replace("test "+nativeNames[0]+" ... ok", "test "+nativeNames[0]+" ... ignored"),e.log.replace("test "+nativeNames[1]+" ... ok", ""),e.log.replace("semio_s_artifact_forms_forms_viewer-", "other-"),e.log+"\n"+"test "+nativeNames[1]+" ... ok"]) {
      await writeFile(join(e.run,"output.log"),log);
      await expect(waitForFormsNativeRun(work,id,signal,e.generated)).rejects.toThrow();
      await expect(waitForFormsNativeRunFile(work,e.generated,"id.txt",signal)).rejects.toThrow();
    }
    await writeFile(join(e.run,"output.log"),e.log);
    await writeFile(join(e.run,"output.log"),e.log.replace("Cargo capture written to", "no capture written to")); await expect(waitForFormsNativeRun(work,id,signal,e.generated)).rejects.toThrow();
    await writeFile(join(e.run,"output.log"),e.log);
    await utimes(e.capture,1,1); await expect(waitForFormsNativeRun(work,id,signal,e.generated)).rejects.toThrow();
    await writeFile(e.capture,JSON.stringify(e.evidence));
    const touched = join(work,formsManifest); await utimes(touched,new Date(e.row.finishedAtMs+2000),new Date(e.row.finishedAtMs+2000));
    await expect(waitForFormsNativeRun(work,id,signal,e.generated)).rejects.toThrow();
    await writeFile(join(e.run,"run.json"),JSON.stringify({...e.row,state:"running"}));
    const cancel = new AbortController(), waiting = waitForFormsNativeRun(work,id,cancel.signal,e.generated); setTimeout(()=>cancel.abort(),20); await expect(waiting).rejects.toThrow();
  } finally { await rm(work,{recursive:true,force:true}); }
});

test("native run selector rejects conflicts and unsafe file names", () => {
  expect(formsNativeRunSelection(undefined, undefined)).toBeUndefined();
  expect(formsNativeRunSelection(undefined, "native-run.txt")).toEqual({file:"native-run.txt"});
  for (const name of ["", ".", "..", "../id", "path/id", "path\\id"]) expect(() => formsNativeRunSelection(undefined, name)).toThrow("Invalid Forms native run file");
  expect(() => formsNativeRunSelection("20261227T012345678Z-123-abc", "id.txt")).toThrow("Conflicting Forms native run options");
});

test("run file rejects malformed IDs and cancellation while absent", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, {recursive:true});
  const work = await mkdtemp(join(generated, "f-"));
  try {
    const signal = new AbortController().signal;
    for (const value of ["", "other", "20261227T012345678Z-123-abc\nextra", " 20261227T012345678Z-123-abc"]) {
      await writeFile(join(work, "id.txt"), value);
      await expect(waitForFormsNativeRunFile(work, work, "id.txt", signal)).rejects.toThrow("Invalid Forms native run id");
    }
    const id = "20261227T012345678Z-123-abc";
    await nativeEvidence(work,id);
    await writeFile(join(work, "generated", "id.txt"), id + "\r\n");
    await waitForFormsNativeRunFile(work, join(work,"generated"), "id.txt", signal);
    const cancel = new AbortController();
    const waiting = waitForFormsNativeRunFile(work, work, "missing.txt", cancel.signal);
    setTimeout(() => cancel.abort(), 20);
    await expect(waiting).rejects.toThrow();
  } finally { await rm(work, {recursive:true,force:true}); }
});

for (const entry of cases) test(entry.name, async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const work = await mkdtemp(join(generated, "p-"));
  const put = async (path: string, value: string) => {
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, value);
  };
  try {
    const source = join(work, "b"), target = join(work, "t");
    const checkout = Object.entries(fixture.checkout);
    await Promise.all([
      put(join(source, "index.html"), fixture.index),
      put(join(source, "assets/app-1a2b.js"), fixture.first["assets/app-1a2b.js"]),
      ...checkout.map(([path, value]) => put(join(target, path), value)),
    ]);
    const snapshot = async (directory: string, prefix = ""): Promise<[string, string][]> => {
      const files: [string, string][] = [];
      for (const entry of await readdir(directory, { withFileTypes: true })) {
        const path = join(prefix, entry.name);
        if (entry.isDirectory()) files.push(...await snapshot(join(directory, entry.name), path));
        else files.push([path, (await readFile(join(directory, entry.name))).toString("base64")]);
      }
      return files.sort(([a], [b]) => a.localeCompare(b));
    };
    const before = await snapshot(target);
    let testedPage = "";
    let previewOrigin = "";
    let nativeGateCalled = false;
    const controller = new AbortController();
    const attempt = stageAcceptedPages({
      source, target, preview: join(work, "v"), site: fixture.site, image: Uint8Array.of(1), signal: controller.signal,
      async verify(origin) {
        previewOrigin = origin;
        const page = await fetch(origin);
        expect(page.status).toBe(200);
        testedPage = await page.text();
        const { window } = new JSDOM(testedPage);
        try {
          expect(window.document.querySelector("#root")).not.toBeNull();
          expect(window.document.title).toBe(fixture.head.title);
        } finally { window.close(); }
        if (entry.verification === "fail") throw Error("Browser journey failed");
        if (entry.verification === "cancel") controller.abort(new Error("Publication cancelled"));
        if (entry.verification === "changed") await put(join(source, "index.html"), fixture.index.replace('id="root"', 'id="changed"'));
      },
      async nativeGate() {
        nativeGateCalled = true;
        expect(testedPage).not.toBe("");
        await expect(fetch(previewOrigin)).rejects.toThrow();
        if (entry.verification === "native-file-fail") {
          const id = "20261227T012345678Z-123-abc";
          const receipt = join(work, ".cache", "f", "runs", id, "run.json");
          await put(receipt, JSON.stringify({id,state:"finished",exitCode:1}));
          setTimeout(() => { void put(join(work, "native-run.txt"), id + "\n"); }, 20);
          await waitForFormsNativeRunFile(work, work, "native-run.txt", controller.signal);
        }
        if (entry.verification === "native-fail") throw Error("Native tests refused");
        if (entry.verification === "native-changed") await put(join(source, "index.html"), fixture.index.replace('id="root"', 'id="changed"'));
        if (entry.verification === "native-cancel") controller.abort(new Error("Publication cancelled"));
      },
    });
    if (entry.verification === "pass") {
      await attempt;
      expect(await readFile(join(target, "index.html"), "utf8")).toBe(testedPage);
    } else {
      const refusal = { fail: "Browser journey failed", cancel: "Publication cancelled", changed: "Verified package changed", "native-fail": "Native tests refused", "native-file-fail": "Forms native tests", "native-changed": "Verified package changed", "native-cancel": "Publication cancelled" };
      await expect(attempt).rejects.toThrow(refusal[entry.verification as keyof typeof refusal]);
      expect(await snapshot(target)).toEqual(before);
    }
    if (entry.verification === "native-fail") expect(nativeGateCalled).toBe(true);
    for (const [path, content] of checkout) expect(await readFile(join(target, path), "utf8")).toBe(content);
  } finally {
    await rm(work, { recursive: true, force: true });
  }
}, 12000);
