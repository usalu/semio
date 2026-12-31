import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { uiTailwindBuildPlugins } from "../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import buildModes from "./build-modes.json";
import graph from "./authored-graph.json";
import schema from "../🔣️.schema.json";
import { DRAW_VITE_WITNESS_INPUTS, drawPagesSourceWitnessV2, drawSourceWitnessPluginsV2, drawSourceWitnessV2 } from "../🟦️.ts";

const ticket = join(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated");
const sha = (s: string) => createHash("sha256").update(s).digest("hex");

test("binds consumed authored inputs and final assets, refusing changed inputs", async () => {
  await mkdir(ticket, { recursive: true });
  const root = await mkdtemp(join(ticket, "vite-witness-"));
  try {
    const inputs = Array.from({ length: DRAW_VITE_WITNESS_INPUTS.length }, (_, i) => String.fromCharCode(97 + i) + ".ts");
    for (const name of inputs) await writeFile(join(root, name), name);
    const out = join(root, "out");
    await mkdir(join(out, "assets"), { recursive: true });
    await writeFile(join(out, "assets", "entry.js"), "asset");
    const html = '<script type="module" src="/assets/entry.js"></script>';
    await writeFile(join(out, "index.html"), html);
    const evidence = { html, startup: ["assets/entry.js"] };
    const witness = drawSourceWitnessV2(root, inputs);
    await witness.start();
    for (const name of inputs) expect(await witness.transform(name, join(root, name))).toBeNull();
    const manifest = await witness.finish(out, evidence);
    expect(new Ajv2020().compile(schema)(manifest)).toBe(true);
    expect(manifest.inputs.map(row => row.sha256)).toEqual(inputs.map(sha));
    expect(manifest.outputs).toEqual([{ path: "assets/entry.js", bytes: 5, sha256: sha("asset") }]);
    expect(JSON.parse(await readFile(join(out, ".semio-vite-sources.json"), "utf8"))).toEqual(manifest);
    await writeFile(join(out, "assets", "entry.js"), "altered");
    expect(sha(await readFile(join(out, "assets", "entry.js"), "utf8"))).not.toBe(manifest.outputs[0].sha256);
    const incomplete = drawSourceWitnessV2(root, inputs);
    await incomplete.start();
    await incomplete.transform(inputs[0], join(root, inputs[0]));
    await expect(incomplete.finish(out, evidence)).rejects.toThrow();
    const changed = drawSourceWitnessV2(root, inputs);
    await changed.start();
    for (const name of inputs) await changed.transform(name, join(root, name));
    await writeFile(join(root, "b.ts"), "changed");
    await expect(changed.finish(out, evidence)).rejects.toThrow();
    await writeFile(join(root, "b.ts"), "b.ts");
    const alteredHtml = drawSourceWitnessV2(root, inputs);
    await alteredHtml.start();for (const name of inputs) await alteredHtml.transform(name, join(root, name));
    await expect(alteredHtml.finish(out, { ...evidence, html: html + " " })).rejects.toThrow("HTML changed");
    await writeFile(join(out, "assets", "early.css"), '@import "https://example.invalid/x.css";');
    const externalCss = drawSourceWitnessV2(root, inputs);
    await externalCss.start();for (const name of inputs) await externalCss.transform(name, join(root, name));
    await expect(externalCss.finish(out, { html, startup: ["assets/early.css", "assets/entry.js"] })).rejects.toThrow("unresolved imports");
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("the Vite build writes a witness for its consumed sources and emitted assets", async () => {
  await mkdir(ticket, { recursive: true });
  const root = await mkdtemp(join(ticket, "vite-build-witness-"));
  try {
    const inputs = Array.from({ length: DRAW_VITE_WITNESS_INPUTS.length }, (_, i) => String.fromCharCode(97 + i) + ".ts");
    for (const [index, name] of inputs.entries()) await writeFile(join(root, name), "export const n" + index + " = " + index + ";");
    await writeFile(join(root, "index.html"), '<script type="module" src="/entry.ts"></script>');
    await writeFile(join(root, "entry.ts"), inputs.map((name, index) => 'import {n' + index + '} from "./' + name + '";').join('\n') + '\nconsole.log(' + inputs.map((_, index) => 'n' + index).join(',') + ');');
    await writeFile(join(root, graph.lazy), 'export { label } from "./transitive.ts";');
    await writeFile(join(root, graph.transitive), 'export const label = "Draw ready";');
    await writeFile(join(root, graph.unused), "export const unused = true;");
    await writeFile(join(root, "entry.ts"), (await readFile(join(root, "entry.ts"), "utf8")) + `\nimport text from "./${graph.queried}?raw"; console.log(text);\nimport("./${graph.lazy}").then(value => console.log(value.label));`);
    await writeFile(join(root, graph.worker), 'import { message } from "./worker-dependency.ts"; self.postMessage(message);');
    await writeFile(join(root, graph.workerDependency), 'export const message = "Draw worker";');
    await writeFile(join(root, graph.palette), "body { outline-color: #e53288; }");
    await writeFile(join(root, graph.style), `@import "tailwindcss" source(none); @import "./${graph.palette}"; body { outline-style: solid; }`);
    await writeFile(join(root, graph.entry), (await readFile(join(root, graph.entry), "utf8")) + `\nimport worker from "./${graph.worker}?worker&url"; import "./${graph.style}"; console.log(worker);`);
    const translations = { en: "System clipboard", de: "Systemzwischenablage" };
    await writeFile(join(root, graph.localization), "\uFEFF" + JSON.stringify(translations));
    await writeFile(join(root, graph.queriedJson), JSON.stringify({ text: "JSON raw import" }));
    await writeFile(join(root, graph.entry), (await readFile(join(root, graph.entry), "utf8"))
      + `\nimport labels from "./${graph.localization}"; import raw from "./${graph.queriedJson}?raw"; console.log(labels.en, labels.de, raw);`);
    const { build } = await import("vite");
    const witness = drawSourceWitnessPluginsV2(root, inputs);
    await build({ root, configFile: false, logLevel: "silent", plugins: [witness.main as never, ...uiTailwindBuildPlugins() as never[]], worker: { plugins: () => [witness.worker() as never] }, build: { outDir: "out", minify: false } });
    const manifest = JSON.parse(await readFile(join(root, "out", ".semio-vite-sources.json"), "utf8"));
    expect(manifest.inputs.map((row: { path: string }) => row.path)).toEqual([...inputs, ...graph.witnessed].sort());
    const jsonRow = manifest.inputs.find((row: { path: string }) => row.path === graph.localization);
    expect(jsonRow.sha256).toBe(sha("\uFEFF" + JSON.stringify(translations)));
    const scripts = (await Promise.all(manifest.outputs.filter((row: { path: string }) => row.path.endsWith(".js"))
      .map((row: { path: string }) => readFile(join(root, "out", row.path), "utf8")))).join("\n");
    expect(scripts).toContain(translations.en);
    expect(scripts).toContain(translations.de);
    expect(scripts).toContain("JSON raw import");
    expect(new Ajv2020().compile(schema)(manifest)).toBe(true);
    expect((await Promise.all(manifest.outputs.map((row: { path: string }) => readFile(join(root, "out", row.path), "utf8")))).join("\n")).toContain("export const n2 = 2;");
    for (const row of manifest.outputs) {
      const bytes = await readFile(join(root, "out", row.path));
      expect(createHash("sha256").update(bytes).digest("hex")).toBe(row.sha256);
    }
    const changing = drawSourceWitnessPluginsV2(root, inputs);
    const mutateStylesheet = {
      name: "change-style-during-build",
      enforce: "pre" as const,
      async transform(_: string, id: string) {
        if (id !== join(root, graph.style).replaceAll("\\", "/")) return;
        await new Promise(resolve => setTimeout(resolve, 12));
        await writeFile(join(root, graph.palette), "body { outline-color: #db0052; }");
      },
    };
    await expect(build({
      root, configFile: false, logLevel: "silent",
      plugins: [changing.main as never, mutateStylesheet, ...uiTailwindBuildPlugins() as never[]],
      worker: { plugins: () => [changing.worker() as never] }, build: { outDir: "changed-out", minify: false },
    })).rejects.toThrow("stylesheet changed during compilation: " + graph.palette);
    await expect(readFile(join(root, "changed-out", ".semio-vite-sources.json"))).rejects.toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("requires browser store, document library, and input sources", () => {
  const paths = [...DRAW_VITE_WITNESS_INPUTS];
  for (const suffix of ["🏪️store/🌐️browser-store/🟦️.ts", "🏪️store/🌐️browser-store/📚️library/🟦️.ts", "🏪️store/🌐️browser-store/🤝️handover/🟦️.ts", "📚️DocumentLibrary/🪝️shell/🟦️.tsx", "🏛️ShellHost/🎯️input-ledger/🟦️.ts", "📐️Canvas2dHost/📷️camera-math/🟦️.ts"]) expect(paths.some(path => path.endsWith(suffix))).toBe(true);
  expect(paths.some(path => path.endsWith("🧭️open-with/📋️clipboard-source.json"))).toBe(true);
  expect(paths.some(path => path.endsWith("📚️DocumentLibrary/🧬️schema/🔣️.json"))).toBe(true);
  expect(paths.length).toBe(schema.properties.inputs.minItems);
});

test("selects only the Draw Pages compiler and leaves the separate local bundle usable", async () => {
  await mkdir(ticket, { recursive: true });
  const root = await mkdtemp(join(ticket, "draw-local-bundle-"));
  try {
    const { build } = await import("vite");
    const inputs = Array.from({ length: DRAW_VITE_WITNESS_INPUTS.length }, (_, i) => String.fromCharCode(97 + i) + ".ts");
    for (const [i, name] of inputs.entries()) await writeFile(join(root, name), "export const n" + i + " = " + i + ";");
    const code = inputs.map((name, i) => `import { n${i} } from "./${name}";`).join("\n") + '\nconsole.log(' + inputs.map((_, i) => "n" + i).join(",") + ');';
    await writeFile(join(root, "index.html"), '<script type="module" src="/entry.ts"></script>');
    await writeFile(join(root, "entry.ts"), code);
    const selection = buildModes.find(mode => mode.name === "Draw local release bundle")!;
    const witness = drawPagesSourceWitnessV2(root, selection, inputs);
    await build({
      root, configFile: false, logLevel: "silent", plugins: witness ? [witness.main as never] : [],
      worker: { plugins: () => witness ? [witness.worker() as never] : [] },
      build: { outDir: "out", assetsDir: "🧶️bundles" },
    });
    expect(await readdir(join(root, "out", "🧶️bundles"))).toHaveLength(1);
    await expect(readFile(join(root, "out", ".semio-vite-sources.json"))).rejects.toThrow();
    for (const mode of buildModes) expect(!!drawPagesSourceWitnessV2(root, mode, inputs)).toBe(mode.pages);
  } finally { await rm(root, { recursive: true, force: true }); }
});

 test("selects glTF only for the static release renderer", () => {
  const base = { command: "build", profile: "release", variant: "stdio-gltf", renderer: "react", staticSite: "1" };
  expect(drawPagesSourceWitnessV2(process.cwd(), base)).toBeDefined();
  for (const change of [{ staticSite: undefined }, { profile: "prototype" }, { renderer: "wgpu" }, { command: "serve" }]) expect(drawPagesSourceWitnessV2(process.cwd(), { ...base, ...change })).toBeUndefined();
});
