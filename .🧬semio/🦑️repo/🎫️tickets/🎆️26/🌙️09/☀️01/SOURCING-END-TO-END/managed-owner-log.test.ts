import { expect, test } from "bun:test";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { awaitManagedOwnerLine } from "./managed-owner-log.ts";

test("managed readiness reads only complete, unambiguous owner lines", async () => {
  const temporary = await mkdtemp(join(import.meta.dir,"🗑️generated","managed-log-"));
  const path = join(temporary,"owner.log"), ready = /^ready (.+)$/u;
  try {
    await writeFile(path,`${"x".repeat(80000)}\nready first\r\nready partial`);
    expect((await awaitManagedOwnerLine(path,() => true,ready,1000))[1]).toBe("first");
    await expect(awaitManagedOwnerLine(path,() => false,ready,1000)).rejects.toThrow("Managed owner stopped");
    await writeFile(path,"ready first\nready second\n");
    await expect(awaitManagedOwnerLine(path,() => true,ready,1000)).rejects.toThrow("more than once");
    const laterOutput = "other work\n".repeat(9000);
    await writeFile(path, `ready before burst\n${laterOutput}`);
    expect((await awaitManagedOwnerLine(path, () => true, ready, 1000))[1]).toBe("before burst");
    await writeFile(path, `ready first\n${laterOutput}ready second\n`);
    await expect(awaitManagedOwnerLine(path, () => true, ready, 1000)).rejects.toThrow("more than once");
    await writeFile(path, `${"x".repeat(65526)}\nready Prüfung\r\n`);
    expect((await awaitManagedOwnerLine(path, () => true, ready, 1000))[1]).toBe("Prüfung");
  } finally { await rm(temporary,{recursive:true,force:true}); }
});
