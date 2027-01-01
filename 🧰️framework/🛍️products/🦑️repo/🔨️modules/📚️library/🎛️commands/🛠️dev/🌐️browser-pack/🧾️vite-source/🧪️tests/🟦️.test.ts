import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { Ajv2020 } from "ajv/dist/2020.js";
import { mkdir, mkdtemp, readFile, rename, rm, symlink, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { DRAW_VITE_WITNESS_INPUTS, GLTF_VITE_WITNESS_INPUTS, GLTF_VITE_WITNESS_OWNER, IFC_VITE_WITNESS_INPUTS, IFC_VITE_WITNESS_OWNER, drawPagesSourceWitnessV2, drawSourceWitnessPluginsV2, DRAW_VITE_WITNESS } from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️draw-source-witness/🟦️.ts";
import { verifyDrawViteSourcesV2, verifyDrawViteStartupV2 } from "../🟦️.ts";
import witnessSchema from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️draw-source-witness/🔣️.schema.json" with { type: "json" };

const ticket = join(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated");
const row = (path: string, value: string) => ({ path, bytes: Buffer.byteLength(value), sha256: createHash("sha256").update(value).digest("hex") });
const order = (a: { path: string }, b: { path: string }) => Buffer.from(a.path).compare(Buffer.from(b.path));

test("IFC Pages binds the exact entry, owner and startup assets", async () => {
  const generated = join(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "ifc-witness-"));
  try {
    const entry = join(root, IFC_VITE_WITNESS_INPUTS[0]);
    await mkdir(dirname(entry), { recursive: true });
    await writeFile(entry, 'console.log("IFC entry");');
    await writeFile(join(root, "index.html"), '<script type="module" src="/@fs/' + entry.replaceAll("\\", "/") + '"></script>');
    const witness = drawPagesSourceWitnessV2(root, { command: "build", profile: "release", variant: "stdio-ifc-4x3", renderer: "react", staticSite: "1" })!;
    const { build } = await import("vite");
    await build({ root, configFile: false, logLevel: "silent", plugins: [witness.main as never], worker: { plugins: () => [witness.worker() as never] }, build: { outDir: "dist" } });
    const dist = join(root, "dist");
    const evidence = await verifyDrawViteSourcesV2(root, dist, undefined, "stdio-ifc-4x3");
    const manifest = JSON.parse(await readFile(join(dist, DRAW_VITE_WITNESS), "utf8"));
    expect(new Ajv2020({ strict: true }).validate(witnessSchema, manifest)).toBe(true);
    expect(manifest.owner).toBe(IFC_VITE_WITNESS_OWNER);
    const entryRow = evidence.startup.find(row => row.path.endsWith(".js"))!;
    verifyDrawViteStartupV2({ entry: entryRow.path, files: evidence.startup.map(row => ({ ...row, start: true })) }, evidence, evidence);
    await expect(verifyDrawViteSourcesV2(root, dist, undefined, "stdio-gltf")).rejects.toThrow();
    const asset = await readFile(join(dist, entryRow.path));
    await writeFile(join(dist, entryRow.path), "stale asset");
    await expect(verifyDrawViteSourcesV2(root, dist, undefined, "stdio-ifc-4x3")).rejects.toThrow();
    await writeFile(join(dist, entryRow.path), asset);
    await writeFile(entry, 'console.log("changed");');
    await expect(verifyDrawViteSourcesV2(root, dist, undefined, "stdio-ifc-4x3")).rejects.toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("admits only a complete current source and exact assets witness", async () => {
  await mkdir(ticket, { recursive: true });
  const root = await mkdtemp(join(ticket, "vs-"));
  try {
    const inputs = DRAW_VITE_WITNESS_INPUTS.map((path, i) => row(path, "source" + i)).sort(order);
    for (const [i, path] of DRAW_VITE_WITNESS_INPUTS.entries()) { await mkdir(dirname(join(root, path)), { recursive: true }); await writeFile(join(root, path), "source" + i); }
    const transitive = "feature.ts";
    await writeFile(join(root, transitive), "feature");
    inputs.push(row(transitive, "feature"));
    inputs.sort(order);
    const dist = join(root, "dist");
    await mkdir(join(dist, "assets"), { recursive: true });
    await writeFile(join(dist, "assets", "entry.js"), "asset");
    await writeFile(join(dist, "assets", "eager.css"), "style");
    await writeFile(join(dist, "assets", "lazy.js"), "lazy");
    const startup = ["assets/eager.css", "assets/entry.js"];
    const outputs = [row(startup[0]!, "style"), row(startup[1]!, "asset"), row("assets/lazy.js", "lazy")];
    const manifest = { version: 2, owner: "os-dev:draw:react", inputs, outputs, startup };
    const save = () => writeFile(join(dist, DRAW_VITE_WITNESS), JSON.stringify(manifest));
    await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
    await save();
    const evidence = await verifyDrawViteSourcesV2(root, dist);
    expect(evidence.startup).toEqual(outputs.slice(0, 2));
    for (const suffix of ["🧭️open-with/📋️clipboard-source.json", "📚️DocumentLibrary/🧬️schema/🔣️.json"]) {
      const localization = inputs.find(input => input.path.endsWith(suffix))!;
      await writeFile(join(dist, DRAW_VITE_WITNESS), JSON.stringify({ ...manifest, inputs: inputs.filter(input => input !== localization) }));
      await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow("missing a required source");
    }
    await save();
    const release = {
      entry: "assets/entry.js",
      files: outputs.map((file, i) => i < 2 ? { ...file, start: true as const } : file),
    };
    verifyDrawViteStartupV2(release, evidence, evidence);
    expect(() => verifyDrawViteStartupV2({ ...release, entry: "assets/lazy.js" }, evidence, evidence)).toThrow(/entry/u);
    expect(() => verifyDrawViteStartupV2({ ...release, files: outputs }, evidence, evidence)).toThrow(/startup/u);
    expect(() => verifyDrawViteStartupV2({ ...release, files: [{ ...outputs[0]!, bytes: 42, start: true }, ...release.files.slice(1)] }, evidence, evidence)).toThrow(/startup/u);
    expect(() => verifyDrawViteStartupV2(release, evidence, { ...evidence, sha256: "0".repeat(64) })).toThrow(/changed/u);
    for (const invalid of [["assets/missing.js"], [...startup].reverse(), [...startup, startup[1]!], []]) {
      await writeFile(join(dist, DRAW_VITE_WITNESS), JSON.stringify({ ...manifest, startup: invalid }));
      await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
    }
    await save();
    await writeFile(join(root, transitive), "changed");
    await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow(transitive);
    await writeFile(join(root, transitive), "feature");
    manifest.inputs.push(row(transitive, "feature"));
    await save();
    await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
    manifest.inputs.pop();
    await save();
    const cancelled = new AbortController();
    cancelled.abort();
    await expect(verifyDrawViteSourcesV2(root, dist, cancelled.signal)).rejects.toThrow();
    await writeFile(join(root, DRAW_VITE_WITNESS_INPUTS[0]), "changed");
    await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
    await writeFile(join(root, DRAW_VITE_WITNESS_INPUTS[0]), "source0");
    for (const [i, path] of DRAW_VITE_WITNESS_INPUTS.entries()) {
      await writeFile(join(root, path), "changed");
      await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
      await writeFile(join(root, path), "source" + i);
    }
    await writeFile(join(dist, "assets", "entry.js"), "altered");
    await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
    await writeFile(join(dist, "assets", "entry.js"), "asset");
    await writeFile(join(dist, "assets", "extra.js"), "extra");
    await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
    await rm(join(dist, "assets", "extra.js"));
    if (process.platform !== "win32") {
      await symlink("entry.js", join(dist, "assets", "link.js"));
      await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
      await rm(join(dist, "assets", "link.js"));
      await rename(join(dist, "assets"), join(dist, "saved-assets"));
      await symlink("saved-assets", join(dist, "assets"));
      await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
      await rm(join(dist, "assets"));
      await rename(join(dist, "saved-assets"), join(dist, "assets"));
    }
    await writeFile(join(dist, DRAW_VITE_WITNESS), "{broken");
    await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
    await writeFile(join(dist, DRAW_VITE_WITNESS), JSON.stringify({ ...manifest, owner: "other" }));
    await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
    manifest.inputs.pop();
    await save();
    await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
});


test("glTF witness binds its Vite entry and held startup to the selected owner", async () => {
  const generated = join(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "gltf-vite-"));
  try {
    const entry = join(root, GLTF_VITE_WITNESS_INPUTS[0]);
    await mkdir(dirname(entry), { recursive: true });
    await writeFile(entry, 'console.log("glTF entry");');
    await writeFile(join(root, "index.html"), '<script type="module" src="/@fs/' + entry.replaceAll("\\", "/") + '"></script>');
    const witness = drawSourceWitnessPluginsV2(root, GLTF_VITE_WITNESS_INPUTS, GLTF_VITE_WITNESS_OWNER);
    const { build } = await import("vite");
    await build({ root, configFile: false, logLevel: "silent", plugins: [witness.main as never], worker: { plugins: () => [witness.worker() as never] }, build: { outDir: "dist" } });
    const dist = join(root, "dist");
    const evidence = await verifyDrawViteSourcesV2(root, dist, undefined, "stdio-gltf");
    const entryRow = evidence.startup.find(row => row.path.endsWith(".js"))!;
    verifyDrawViteStartupV2({ entry: entryRow.path, files: evidence.startup.map(row => ({ ...row, start: true })) }, evidence, evidence);
    await expect(verifyDrawViteSourcesV2(root, dist)).rejects.toThrow();
    const asset = await readFile(join(dist, entryRow.path));
    await writeFile(join(dist, entryRow.path), "stale asset");
    await expect(verifyDrawViteSourcesV2(root, dist, undefined, "stdio-gltf")).rejects.toThrow();
    await writeFile(join(dist, entryRow.path), asset);
    await writeFile(entry, 'console.log("changed");');
    await expect(verifyDrawViteSourcesV2(root, dist, undefined, "stdio-gltf")).rejects.toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
});
