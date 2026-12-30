/** ⏱️ Times the patched exclusive creation, with and without the deferred roster comparison, in a mirror of the filesystem module given as first argument. */
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";

const mirror = process.argv[2]!;
process.on("unhandledRejection", () => {});
const api = await import(join(mirror, "🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts"));

async function measure(count: number, fresh: boolean): Promise<void> {
  const root = join(mirror, `tree-${count}-${fresh}`);
  mkdirSync(root, { recursive: true });
  let checks = 0, refused = false;
  const started = performance.now();
  const build = () => api.withArtifactRelativeDirectoryV1(root, () => { checks++; }, async (base: any) => {
    await base.withNewDirectory("w", async () => {});
    await base.withDirectory("w", async (parent: any) => {
      for (let index = 0; index < count; index++) await parent.withNewDirectory(String(index), async (child: any) => { await child.withNewFile("package.json", async (file: any) => { file.write(Buffer.from("{}"), 0, 2, 0); file.sync(); }); });
    });
  });
  await (fresh ? api.withArtifactRelativeFreshRosterV1(build) : build());
  const milliseconds = Math.round(performance.now() - started);
  try {
    const again = () => api.withArtifactRelativeDirectoryV1(root, () => {}, (base: any) => base.withDirectory("w", (parent: any) => parent.withNewDirectory("0", async () => {})));
    await (fresh ? api.withArtifactRelativeFreshRosterV1(again) : again());
  } catch { refused = true; }
  console.log(JSON.stringify({ count, fresh, milliseconds, checks, existingNameRefused: refused }));
  rmSync(root, { recursive: true, force: true });
}

for (const count of [20, 310]) for (const fresh of [false, true]) await measure(count, fresh);
