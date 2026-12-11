/** 🔑️ Maintains owner traversal for the three observed package inodes while the two Draw builds still exist. */
import assert from "node:assert/strict";
import { constants } from "node:fs";
import { lstat, open } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";

assert(process.platform === "darwin" && process.getuid);
const owner = BigInt(process.getuid());
const processes = Bun.argv.slice(2).map(Number);
assert(processes.length === 2 && processes.every(pid => Number.isSafeInteger(pid) && pid > 1));
const targets = [["🖼️canvas", 755521n], ["◻️2d", 735412n], ["🔲️pixels", 748099n]] as const;
const alive = (pid: number) => {
    try { process.kill(pid, 0); return true; }
    catch (error) { if ((error as NodeJS.ErrnoException).code === "ESRCH") return false; throw error; }
};
const until = Date.now() + 1_200_000;
while (Date.now() < until && processes.some(alive)) {
    for (const [module, inode] of targets) {
        const path = `🧰️framework/🔨️modules/${module}/📦️packages/🦀️rust`;
        const named = await lstat(path, { bigint: true });
        assert(named.isDirectory() && named.ino === inode && named.uid === owner, `Source identity changed for ${module}`);
        if ((named.mode & 0o777n) !== 0o666n) continue;
        const file = await open(path, constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW);
        try {
            const held = await file.stat({ bigint: true });
            assert(held.isDirectory() && held.dev === named.dev && held.ino === inode && held.uid === owner);
            if ((held.mode & 0o777n) !== 0o666n) continue;
            await file.chmod(Number(held.mode & 0o7777n) | 0o100);
            console.log(JSON.stringify({ module, affectedAt: String(held.ctimeNs), restoredAt: new Date().toISOString() }));
        } finally { await file.close(); }
    }
    await delay(1000);
}
