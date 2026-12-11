/** 🧪️ Reproduces the actual replica sweep against an isolated directory symlink. */
import { expect, test } from "bun:test";
import { chmod, lstat, mkdir, mkdtemp, readdir, readlink, rm, symlink } from "node:fs/promises";
import { join } from "node:path";
import { unlinkOwnedLeafV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🚮️unlink/🟦️.ts";

test("replica displaced sweep removes a directory symlink without changing its target mode", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const sandbox = await mkdtemp(join(generated, "mode-proof-"));
  try {
    const victim = join(sandbox, "victim"), staging = join(sandbox, "staging");
    await mkdir(victim, { mode: 0o755 });
    await chmod(victim, 0o755);
    await mkdir(staging);
    await symlink(victim, join(staging, "displaced-proof"), "dir");
    expect(await readlink(join(staging, "displaced-proof"))).toBe(victim);
    const source = await Bun.file("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts").text();
    const snippet = source.match(/async function sweepDisplaced\(directory:string\):Promise<void>\{[\s\S]*?\n\}/)?.[0];
    if (!snippet) throw Error("actual sweep source unavailable");
    const js = new Bun.Transpiler({ loader: "ts" }).transformSync(snippet);
    const sweep = new Function("readdir", "join", "unlinkOwnedLeafV1", "displacedPrefix", js + ";return sweepDisplaced")(readdir, join, unlinkOwnedLeafV1, "displaced-");
    await sweep(staging);
    expect((await lstat(victim)).mode & 0o777).toBe(0o755);
    expect(await lstat(join(staging, "displaced-proof")).then(() => true, () => false)).toBe(false);
  } finally { await chmod(join(sandbox, "victim"), 0o700).catch(() => {}); await rm(sandbox, { recursive: true, force: true }); }
});
