import { expect, test } from "bun:test";
import { parseDwgInventoryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📦️dwg-inventory.ts";
import { rootDevBrowserFreshCapabilitiesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts";
import { resolve } from "node:path";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";

const inventory = { version: 1, owner: "os-dev:stdio-dwg-ac1024:react", files: [{ name: "index.html", byteLength: 3, sha256: "a".repeat(64) }] };
const digest = (text: string) => createHash("sha256").update(text).digest("hex");
const parse = (text: string, maximumBytes = 8192) => parseDwgInventoryV1(text, maximumBytes, digest(text));

test("DWG handoff admits only the canonical release owner's inventory", () => {
  expect(parse(JSON.stringify(inventory))).toEqual(inventory);
  expect(() => parse("{")).toThrow();
  expect(() => parse(JSON.stringify({ ...inventory, owner: "os-dev:other:react" }))).toThrow();
  expect(() => parse(JSON.stringify({ ...inventory, files: [...inventory.files, ...inventory.files] }))).toThrow();
  expect(() => parse(JSON.stringify(inventory), 10)).toThrow();
  expect(() => parseDwgInventoryV1(JSON.stringify(inventory), 8192, "0".repeat(64))).toThrow("transport differs");
});

test("DWG pack receives a release Original only for three absolute paths", async () => {
  const argv = ["dev", "browser-pack-dwg", ...["inventory", "checkout", "output"].map(name => resolve(name)), "a".repeat(64)];
  expect((await rootDevBrowserFreshCapabilitiesV1(process.cwd(), argv, {}))?.buildMode).toBe("release");
  expect(await rootDevBrowserFreshCapabilitiesV1(process.cwd(), argv.slice(0, -1), {})).toBeNull();
  expect(await rootDevBrowserFreshCapabilitiesV1(process.cwd(), ["dev", "browser-pack-dwg", "relative", ...argv.slice(3)], {})).toBeNull();
  await expect(rootDevBrowserFreshCapabilitiesV1(process.cwd(), argv, { SEMIO_BUILD_MODE: "prototype" })).rejects.toThrow();
});

test("static pack excludes only the root artifact metadata", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "pack-law-"));
  try {
    const source = join(root, "source"), output = join(root, "output");
    await mkdir(join(source, "assets"), { recursive: true });
    await writeFile(join(source, "index.html"), '<script type="module" src="/assets/main.js"></script>');
    await writeFile(join(source, "assets", "main.js"), "export default 1;");
    await writeFile(join(source, ".semio-artifact.json"), "root metadata");
    await writeFile(join(source, "assets", ".semio-artifact.json"), "nested payload");
    await packStaticSite({ source, out: output });
    expect(await Bun.file(join(output, ".semio-artifact.json")).exists()).toBe(false);
    expect(await readFile(join(output, "assets", ".semio-artifact.json"), "utf8")).toBe("nested payload");
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("launcher awaits retained packing before it starts candidate verification", async () => {
  const launcher = await readFile(join(import.meta.dir, "build-and-stage-dwg.mjs"), "utf8");
  const pack = launcher.indexOf('await run(["./📜️script.ts","dev","browser-pack-dwg"');
  const stage = launcher.indexOf('await run(["capacity","run","--memory=768"');
  expect(pack).toBeGreaterThan(-1);
  expect(stage).toBeGreaterThan(pack);
  const helper = await readFile(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📦️dwg-inventory.ts", import.meta.url), "utf8");
  expect(helper.indexOf("await packStaticSite(")).toBeGreaterThan(helper.indexOf("await withViteArtifactInventoryV1("));
});


test("launcher retains inventory and resume still passes both proof gates", async () => {
  const launcher = await readFile(join(import.meta.dir, "build-and-stage-dwg.mjs"), "utf8");
  expect(launcher).toContain('arguments_[0] === "--resume"');
  expect(launcher).toContain('if (!resumed) await run(["./📜️script.ts","dev","playground"');
  expect(launcher).toContain('if (!resumed) { await writeFile(retained, inventories[0], {flag:"wx"})');
  expect(launcher).toContain('const receipt = retained, packed = join(candidate,"p")');
  expect(launcher.indexOf('"browser-pack-dwg",receipt')).toBeLessThan(launcher.indexOf('"--memory=768"'));
  expect(launcher).toContain('finally { await rm(candidate,{recursive:true,force:true}); }');
});


test("resume inventory enforces the byte cap before and during reading", async () => {
  const {INVENTORY_LIMIT,readInventoryFile}=await import("./inventory-read.mjs");
  const source=(declared:number,actual:number)=>({stat:async()=>({isFile:()=>true,size:declared}),read:async(buffer:Buffer,offset:number,length:number,position:number)=>{const count=Math.min(length,Math.max(0,actual-position));buffer.fill(97,offset,offset+count);return {bytesRead:count};}});
  expect((await readInventoryFile(source(INVENTORY_LIMIT,INVENTORY_LIMIT))).length).toBe(INVENTORY_LIMIT);
  await expect(readInventoryFile(source(INVENTORY_LIMIT+1,INVENTORY_LIMIT+1))).rejects.toThrow("exceeds transport limit");
  await expect(readInventoryFile(source(1,INVENTORY_LIMIT+1))).rejects.toThrow("exceeds transport limit");
});

test("retained inventory reads preserve its exact UTF-8 bytes for the digest gate", async () => {
  const { readInventory } = await import("./inventory-read.mjs");
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "receipt-bytes-"));
  try {
    const receipt = join(root, "inventory.json");
    const bytes = Buffer.from("\ufeff{\"name\":\"Zeichnung 🖊️\"}", "utf8");
    await writeFile(receipt, bytes);
    const actualDigest = digest(await readInventory(receipt));
    const independentDigest = new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
    expect(actualDigest).toBe(independentDigest);
    await writeFile(receipt, Uint8Array.of(0xff));
    await expect(readInventory(receipt)).rejects.toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
});
