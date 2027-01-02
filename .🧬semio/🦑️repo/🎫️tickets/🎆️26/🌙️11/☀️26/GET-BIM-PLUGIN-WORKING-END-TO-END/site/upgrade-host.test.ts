import { expect, test } from "bun:test";
import { createServer } from "node:net";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { startUpgradeHostV1, stopUpgradeHostV1 } from "./upgrade.mjs";

test("the upgrade host survives an occupied legacy port and owns its ephemeral address", async () => {
  const parent = join(import.meta.dirname, "..", "🗑️generated");
  const work = mkdtempSync(join(parent, "h-"));
  const blocker = createServer();
  let owns = false;
  try {
    try {
      await new Promise<void>((resolve, reject) => blocker.once("error", reject).listen(6363, "127.0.0.1", resolve));
      owns = true;
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EADDRINUSE") throw error;
    }
    writeFileSync(join(work, "index.html"), "owned");
    const script = join(import.meta.dirname, "pages-server.mjs"), log = join(work, "log");
    await expect(startUpgradeHostV1(script, [work, "6363", log], { timeout: 5000 })).rejects.toThrow();
    const a = await startUpgradeHostV1(script, [work, "0", log], { timeout: 5000 });
    const b = await startUpgradeHostV1(script, [work, "0", log], { timeout: 5000 });
    try {
      expect(a.url).not.toBe(b.url);
      expect(new URL(a.url).hostname).toBe("127.0.0.1");
      expect(await (await fetch(a.url)).text()).toBe("owned");
      expect(await (await fetch(b.url)).text()).toBe("owned");
    } finally {
      await Promise.all([stopUpgradeHostV1(a), stopUpgradeHostV1(b)]);
    }
    await expect(fetch(a.url)).rejects.toThrow();
    await expect(fetch(b.url)).rejects.toThrow();
  } finally {
    if (owns) await new Promise<void>(resolve => blocker.close(() => resolve()));
    rmSync(work, { recursive: true, force: true });
  }
});

test("invalid readiness stops the spawned host before returning", async () => {
  const parent = join(import.meta.dirname, "..", "🗑️generated"), work = mkdtempSync(join(parent, "h-"));
  const file = join(work, "host.mjs"), pidFile = join(work, "pid");
  try {
    writeFileSync(file, `import { writeFileSync } from "node:fs"; writeFileSync(process.argv[3], String(process.pid)); process.send({schema:"semio.pages-host-ready/v1",pid:process.pid,root:"wrong",host:"127.0.0.1",port:1234}); setInterval(() => {}, 1000);`);
    await expect(startUpgradeHostV1(file, [work, pidFile], { timeout: 5000 })).rejects.toThrow("Invalid union host readiness");
    const pid = Number(readFileSync(pidFile, "utf8"));
    expect(() => process.kill(pid, 0)).toThrow();
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});

test("a host that never reports readiness is stopped on timeout", async () => {
  const parent = join(import.meta.dirname, "..", "🗑️generated"), work = mkdtempSync(join(parent, "h-"));
  const file = join(work, "host.mjs"), pidFile = join(work, "pid");
  try {
    writeFileSync(file, `import { writeFileSync } from "node:fs"; writeFileSync(process.argv[3], String(process.pid)); setInterval(() => {}, 1000);`);
    await expect(startUpgradeHostV1(file, [work, pidFile], { timeout: 1000 })).rejects.toThrow("timed out");
    const pid = Number(readFileSync(pidFile, "utf8"));
    expect(() => process.kill(pid, 0)).toThrow();
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});

test("loss of the owner IPC channel closes the host", async () => {
  const parent = join(import.meta.dirname, "..", "🗑️generated"), work = mkdtempSync(join(parent, "h-"));
  let host: Awaited<ReturnType<typeof startUpgradeHostV1>> | undefined;
  try {
    host = await startUpgradeHostV1(join(import.meta.dirname, "pages-server.mjs"), [work, "0", join(work, "log")], { timeout: 5000 });
    host.child.disconnect();
    await Promise.race([host.ended, new Promise((_, reject) => setTimeout(() => reject(Error("host survived disconnect")), 5000))]);
    await expect(fetch(host.url)).rejects.toThrow();
  } finally {
    if (host) await stopUpgradeHostV1(host);
    rmSync(work, { recursive: true, force: true });
  }
});
