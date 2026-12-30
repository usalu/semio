import { test, expect } from "bun:test";
import { mkdir, rm } from "node:fs/promises";
import { join } from "node:path";
import { withDescriptorPairWriteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🔒️pair-lease/🟦️.ts";

test("descriptor pair writes serialize by physical owner and release after failure", async () => {
  const root = join(import.meta.dir, "🗑️generated");
  const owner = join(root, "po"), directory = join(root, "pl");
  await mkdir(owner, { recursive: true });
  await mkdir(directory, { recursive: true });
  try {
    let active = 0, maximum = 0, completed = 0;
    const run = (path: string) => withDescriptorPairWriteV1(directory, path, new AbortController().signal, undefined, async () => {
      active++; maximum = Math.max(maximum, active); await Bun.sleep(30); completed++; active--;
    });
    await Promise.all([run(owner), run(join(owner, "."))]);
    expect(maximum).toBe(1);
    expect(completed).toBe(2);
    await expect(withDescriptorPairWriteV1(directory, owner, new AbortController().signal, undefined, async () => { throw Error("consumer failed"); })).rejects.toThrow("consumer failed");
    await run(owner);
    expect(completed).toBe(3);
  } finally { await rm(owner, { recursive: true, force: true }); await rm(directory, { recursive: true, force: true }); }
});
