import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const source = resolve(process.argv[2]!);
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
await mkdir(generated, { recursive: true });
const entry = join(generated, "world-lane-browser-entry.ts");
await writeFile(entry, [
  "import { createWorldLaneVerificationV1, scheduleWorldLaneVerificationV1 } from " + JSON.stringify(source) + ";",
  "import { windowResourceTextDigest } from '@semio-tech/ui-contract/window-resource';",
  "import fixture from " + JSON.stringify(source.slice(0, -3) + ".json") + ";",
  "Object.assign(globalThis, { createWorldLaneVerificationV1, scheduleWorldLaneVerificationV1, windowResourceTextDigest, fixture });",
].join("\n"));
const bundle = await Bun.build({ entrypoints: [entry], target: "browser", format: "esm", minify: { syntax: true }, define: { "import.meta.vitest": "undefined" } });
if (!bundle.success) throw new Error(bundle.logs.map(String).join("\n"));
const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
  const page = await browser.newPage();
  await page.addScriptTag({ type: "module", content: await bundle.outputs[0]!.text() });
  await page.waitForFunction(() => Object.hasOwn(globalThis, "createWorldLaneVerificationV1"));
  const result = await page.evaluate(async () => {
    const input = globalThis as typeof globalThis & {
      createWorldLaneVerificationV1: typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/world-committed.ts").createWorldLaneVerificationV1;
      scheduleWorldLaneVerificationV1: typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/world-committed.ts").scheduleWorldLaneVerificationV1;
      windowResourceTextDigest: (parts: string[]) => string;
      fixture: { revision: string; large: { unit: string; repeat: number; instances: string } };
    };
    const fixtures = input.fixture;
    const meshText = JSON.stringify([{ id: "mesh", kind: "glb", url: fixtures.large.unit.repeat(fixtures.large.repeat) }]);
    const instances = fixtures.large.instances;
    const texts = new Map([["framework.scene.world3d.meshes", meshText], ["framework.scene.world3d.instances", instances]]);
    const encoder = new TextEncoder();
    const lanes = [ ["meshes", meshText], ["instances", instances] ].map(([lane, text]) => ({ lane, bytes: encoder.encode(text!).length, hash: input.windowResourceTextDigest([text!]) }));
    const spine = { committedRevision: fixtures.revision, lanes };
    const results = [];
    for (const mode of ["timer", "host", "host", "timer", "timer", "host"]) {
      const verifier = input.createWorldLaneVerificationV1(spine, texts)!;
      let slices = 0, longestSliceMs = 0;
      const wrapped = { ...verifier, advance: () => {
        const start = performance.now();
        const value = verifier.advance();
        slices++;
        longestSliceMs = Math.max(longestSliceMs, performance.now() - start);
        return value;
      } };
      const timer = (run: () => void) => {
        const token = setTimeout(run, 0);
        return () => clearTimeout(token);
      };
      const start = performance.now();
      await new Promise<void>((complete, fail) => {
        const timeout = setTimeout(() => fail(new Error("World verifier timed out")), 15_000);
        const finish = () => { clearTimeout(timeout); complete(); };
        input.scheduleWorldLaneVerificationV1(wrapped, finish, mode === "timer" ? timer : undefined);
      });
      if (!verifier.matches(spine, texts)) throw new Error("World verifier rejected the expected fixture");
      results.push({ mode, slices, elapsedMs: performance.now() - start, longestSliceMs });
      verifier.cancel();
    }
    const modelledBytes = lanes.reduce((bytes, lane) => bytes + lane.bytes, 0);
    return { bytes: modelledBytes, results };
  });
  const summary = Object.fromEntries(["timer", "host"].map(mode => {
    const values = result.results.filter(row => row.mode === mode).map(row => row.elapsedMs).sort((a, b) => a - b);
    return [mode, values[1]];
  }));
  console.log(JSON.stringify({ chrome: browser.version(), ...result, medianMs: summary }, null, 2));
} finally { await browser.close(); }
