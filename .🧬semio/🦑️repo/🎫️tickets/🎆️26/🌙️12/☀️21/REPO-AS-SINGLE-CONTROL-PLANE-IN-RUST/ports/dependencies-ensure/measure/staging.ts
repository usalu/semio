/** ⏱️ Times the anchored staging calls of `stageJavascriptDependencyDescriptorGroupV1` on generated files in the scratch folder given as first argument. */
import { mkdirSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";

const repository = resolve(import.meta.dir.slice(0, import.meta.dir.indexOf("/.🧬semio/")));
const { withArtifactRelativeDirectoryV1 } = await import(join(repository, "🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts"));
const scratch = process.argv[2]!, bytes = Buffer.alloc(1500, "x"), check = () => { checks++; };
let checks = 0;
const { captureBoundedSourceRevisionV1, implementationPinnedV1 } = await import(join(repository, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🟨️.mjs"));
const opening = join(repository, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store");

const within = async (directory: any, parts: readonly string[], run: (leaf: any) => Promise<void>): Promise<void> =>
  parts.length ? directory.withDirectory(parts[0]!, (child: any) => within(child, parts.slice(1), run)) : run(directory);

async function measure(count: number): Promise<void> {
  const root = join(scratch, `anchored-${count}`);
  mkdirSync(root, { recursive: true });
  const spent = { directory: 0, file: 0, sync: 0 };
  const timed = async (key: keyof typeof spent, run: () => unknown) => { const from = performance.now(); await run(); spent[key] += performance.now() - from; };
  checks = 0;
  const started = performance.now();
  await withArtifactRelativeDirectoryV1(root, check, async (base: any) => {
    await base.withNewDirectory("w", async () => {});
    for (let index = 0; index < count; index++) {
      await timed("directory", () => within(base, ["w"], (parent) => parent.withNewDirectory(String(index), async () => {})));
      await timed("file", () => within(base, ["w", String(index)], async (parent) => {
        await parent.withNewFile("package.json", async (file: any) => { file.write(bytes, 0, bytes.length, 0); await timed("sync", () => file.sync()); });
        await timed("sync", () => parent.sync());
        await parent.entry("package.json");
      }));
    }
  });
  console.log(JSON.stringify({ count, total: Math.round(performance.now() - started), directory: Math.round(spent.directory), file: Math.round(spent.file), explicitSync: Math.round(spent.sync), checks }));
  rmSync(root, { recursive: true, force: true });
}

for (const count of [20, 80, 310]) await measure(count);
const sources = [join(opening, "🟦️.ts"), join(opening, "🎟️reservation/🟦️.ts")];
const from = performance.now();
for (let index = 0; index < 1000; index++) for (const source of sources) captureBoundedSourceRevisionV1(source, 8388608);
console.log(JSON.stringify({ pinned: implementationPinnedV1(), millisecondsPerStoreSourceCheck: (performance.now() - from) / 1000 }));
