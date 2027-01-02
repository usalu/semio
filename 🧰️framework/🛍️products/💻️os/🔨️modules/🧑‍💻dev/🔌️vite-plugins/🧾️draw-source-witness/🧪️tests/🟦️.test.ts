import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { uiTailwindBuildPlugins } from "../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import { semioEmojiIndexHtmlVitePlugin } from "@semio-tech/ui-styling/builder/vite/site-html";
import buildModes from "./build-modes.json";
import graph from "./authored-graph.json";
import schema from "../🔣️.schema.json";
import block from "../🧱️block.json";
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
    const evidence = { html, entry: "index.html" as const, startup: ["assets/entry.js"] };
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
    await expect(externalCss.finish(out, { html, entry: "index.html", startup: ["assets/early.css", "assets/entry.js"] })).rejects.toThrow("unresolved imports");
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
    const rawText = "\uFEFFDraw’s raw notes\nKeep the line breaks.";
    await writeFile(join(root, graph.queriedText), rawText);
    await writeFile(join(root, graph.entry), (await readFile(join(root, graph.entry), "utf8"))
      + `\nimport rawText from "./${graph.queriedText}?raw"; console.log(rawText);`);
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
    expect(scripts).toContain("Keep the line breaks.");
    expect(manifest.inputs.find((row: { path: string }) => row.path === graph.queriedText)?.sha256).toBe(sha(rawText));
    expect(manifest.inputs.find((row: { path: string }) => row.path === "index.html")?.sha256).toBe(sha(await readFile(join(root, "index.html"), "utf8")));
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
    await writeFile(join(root, graph.palette), "body { outline-color: #e53288; }");
    const changingRaw = drawSourceWitnessPluginsV2(root, inputs);
    const mutateRawSource = {
      name: "change-raw-source-after-load",
      enforce: "pre" as const,
      async transform(_: string, id: string) {
        if (id !== join(root, graph.queriedText).replaceAll("\\", "/") + "?raw") return;
        await writeFile(join(root, graph.queriedText), "changed after Vite loaded the raw module");
      },
    };
    await expect(build({
      root, configFile: false, logLevel: "silent",
      plugins: [mutateRawSource, changingRaw.main as never, ...uiTailwindBuildPlugins() as never[]],
      worker: { plugins: () => [changingRaw.worker() as never] }, build: { outDir: "raw-changed-out", minify: false },
    })).rejects.toThrow("input changed or was replaced before transformation: " + graph.queriedText);
    await expect(readFile(join(root, "raw-changed-out", ".semio-vite-sources.json"))).rejects.toThrow();
    await writeFile(join(root, graph.queriedText), rawText);
    const changingHtml = drawSourceWitnessPluginsV2(root, inputs);
    const mutateHtmlSource = {
      name: "change-entry-html-after-load",
      enforce: "pre" as const,
      async transform(_: string, id: string) {
        if (id !== join(root, "index.html").replaceAll("\\", "/")) return;
        await writeFile(join(root, "index.html"), '<title>Changed after Vite loaded the entry</title><script type="module" src="/entry.ts"></script>');
      },
    };
    await expect(build({
      root, configFile: false, logLevel: "silent",
      plugins: [mutateHtmlSource, changingHtml.main as never, ...uiTailwindBuildPlugins() as never[]],
      worker: { plugins: () => [changingHtml.worker() as never] }, build: { outDir: "html-changed-out", minify: false },
    })).rejects.toThrow("input changed or was replaced before transformation: index.html");
    await expect(readFile(join(root, "html-changed-out", ".semio-vite-sources.json"))).rejects.toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("witnesses the authored emoji Pages entry and its static host aliases", async () => {
  await mkdir(ticket, { recursive: true });
  const root = await mkdtemp(join(ticket, "vite-emoji-entry-"));
  try {
    const inputs = Array.from({ length: DRAW_VITE_WITNESS_INPUTS.length }, (_, i) => "source-" + i + ".ts");
    for (const [index, path] of inputs.entries()) await writeFile(join(root, path), "export const value = " + index + ";");
    const imports = inputs.map((path, index) => `import {value as value${index}} from "./${path}";`).join("\n");
    await writeFile(join(root, "entry.ts"), imports + "\nconsole.log(" + inputs.map((_, i) => "value" + i).join(",") + ");");
    const html = '<title>Draw test</title><script type="module" src="/entry.ts"></script>';
    await writeFile(join(root, graph.canonicalHtml), html);
    const { build } = await import("vite");
    const witness = drawSourceWitnessPluginsV2(root, inputs);
    await build({
      root, configFile: false, logLevel: "silent",
      plugins: [witness.main as never, semioEmojiIndexHtmlVitePlugin(root, graph.canonicalHtml) as never],
      build: { outDir: "out", minify: false },
    });
    const output = join(root, "out");
    const canonical = await readFile(join(output, graph.canonicalHtml), "utf8");
    for (const alias of graph.htmlAliases) expect(await readFile(join(output, alias), "utf8")).toBe(canonical);
    const manifest = JSON.parse(await readFile(join(output, ".semio-vite-sources.json"), "utf8"));
    expect(manifest.inputs.find((row: { path: string }) => row.path === graph.canonicalHtml)).toEqual({
      path: graph.canonicalHtml, bytes: Buffer.byteLength(html), sha256: sha(html),
    });
    expect(manifest.startup).toHaveLength(1);
    expect(new Ajv2020().compile(schema)(manifest)).toBe(true);
    const changed = drawSourceWitnessPluginsV2(root, inputs);
    const replaceAlias = {
      name: "replace-pages-alias-after-copy",
      enforce: "post" as const,
      closeBundle() {
        writeFileSync(join(root, "bad-alias", graph.htmlAliases[1]!), "<title>Wrong entry</title>");
      },
    };
    await expect(build({
      root, configFile: false, logLevel: "silent",
      plugins: [changed.main as never, semioEmojiIndexHtmlVitePlugin(root, graph.canonicalHtml) as never, replaceAlias],
      build: { outDir: "bad-alias", minify: false },
    })).rejects.toThrow("HTML changed after startup observation: " + graph.htmlAliases[1]);
    await expect(readFile(join(root, "bad-alias", ".semio-vite-sources.json"))).rejects.toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("requires browser store, document library, and input sources", () => {
  const paths = [...DRAW_VITE_WITNESS_INPUTS];
  for (const suffix of ["🏪️store/🌐️browser-store/🟦️.ts", "🏪️store/🌐️browser-store/📚️library/🟦️.ts", "🏪️store/🌐️browser-store/🤝️handover/🟦️.ts", "📚️DocumentLibrary/🪝️shell/🟦️.tsx", "🏛️ShellHost/🎯️input-ledger/🟦️.ts", "📐️Canvas2dHost/📷️camera-math/🟦️.ts"]) expect(paths.some(path => path.endsWith(suffix))).toBe(true);
  expect(paths.some(path => path.endsWith("🧭️open-with/📋️clipboard-source.json"))).toBe(true);
  expect(paths.some(path => path.endsWith("📚️DocumentLibrary/🧬️schema/🔣️.json"))).toBe(true);
  const drawPolicy = schema.allOf.find(rule => rule.if.properties.owner.const === "os-dev:draw:react");
  expect(paths.length).toBe(drawPolicy?.then.properties.inputs.minItems);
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

test("Block Pages observes every owned renderer input and attests the emitted asset", async () => {
  const page = buildModes.find(mode => mode.name === "Draw Pages release")!;
  const selection = { ...page, variant: block.variant };
  expect(drawPagesSourceWitnessV2(process.cwd(), selection)).toBeDefined();
  for (const change of [{ staticSite: undefined }, { profile: "prototype" }, { renderer: "wgpu" }, { command: "serve" }]) {
    expect(drawPagesSourceWitnessV2(process.cwd(), { ...selection, ...change })).toBeUndefined();
  }

  const generated = join(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "block-witness-"));
  try {
    const inputs = block.inputs.map((_, index) => "source-" + index + ".ts");
    const authored = inputs.map((_, index) => "export const source" + index + " = " + index + ";");
    for (const [index, path] of inputs.entries()) await writeFile(join(root, path), authored[index]!);
    const entry = inputs.map((path, index) => 'import { source' + index + ' } from "./' + path + '";').join("\n");
    await writeFile(join(root, "entry.ts"), entry + "\nconsole.log(" + inputs.map((_, index) => "source" + index).join(",") + ");");
    await writeFile(join(root, "index.html"), '<script type="module" src="/entry.ts"></script>');
    const witness = drawPagesSourceWitnessV2(root, selection, inputs)!;
    const { build } = await import("vite");
    await build({ root, configFile: false, logLevel: "silent", plugins: [witness.main as never], build: { outDir: "out" } });
    const out = join(root, "out");
    const recorded = JSON.parse(await readFile(join(out, ".semio-vite-sources.json"), "utf8")) as {
      owner: string; inputs: { path: string; sha256: string }[]; outputs: { path: string; bytes: number; sha256: string }[]; startup: string[];
    };
    expect(new Ajv2020().compile(schema)(recorded)).toBe(true);
    expect(recorded.owner).toBe(block.owner);
    const digests = new Map(recorded.inputs.map(row => [row.path, row.sha256]));
    expect(inputs.map(path => digests.get(path))).toEqual(authored.map(sha));
    expect(recorded.startup).toHaveLength(1);
    const [asset] = recorded.outputs;
    expect(asset?.path).toBe(recorded.startup[0]);
    const script = await readFile(join(out, asset!.path));
    expect([asset!.bytes, asset!.sha256]).toEqual([script.length, createHash("sha256").update(script).digest("hex")]);
  } finally { await rm(root, { recursive: true, force: true }); }
});
