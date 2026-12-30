import { mkdir, readFile, rm } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { z } from "zod";

const ticket = dirname(fileURLToPath(import.meta.url));
const output = join(ticket, "🗑️generated", "mesh-receipt-probe");
const compiler = process.env.RUSTC ?? resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
const fixture = z.object({ pages: z.array(z.number().int().nonnegative()).nonempty(), finalPage: z.number().int().nonnegative(), invalidPage: z.number().int().nonnegative() }).parse(JSON.parse(await readFile("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🧾️mesh-preview-receipt.json", "utf8")));
if (fixture.pages.some((page, index) => page !== index) || fixture.pages.at(-1) !== fixture.finalPage || fixture.invalidPage === 0) throw new Error("Invalid receipt fixture");
const env = { ...process.env, MESH_PROBE_PAGES: fixture.pages.join(","), MESH_PROBE_FINAL: String(fixture.finalPage), MESH_PROBE_INVALID: String(fixture.invalidPage) };
const run = async args => {
  const child = Bun.spawn(args, { stdout: "inherit", stderr: "inherit", env });
  const code = await child.exited;
  if (code !== 0) throw new Error(`Probe exited ${code}`);
};
await mkdir(dirname(output), { recursive: true });
try {
  await run([compiler, "--edition=2021", join(ticket, "mesh-receipt-probe.rs"), "-o", output]);
  await run([output]);
} finally {
  await rm(output, { force: true });
}
