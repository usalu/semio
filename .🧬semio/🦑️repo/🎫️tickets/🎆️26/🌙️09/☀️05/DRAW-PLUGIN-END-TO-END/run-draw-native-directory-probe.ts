/** 🔧️ Preserves owner traversal during one native verification attempt while a local metadata writer is being traced. */
import assert from "node:assert/strict";
import { constants } from "node:fs";
import { lstat, open } from "node:fs/promises";

assert(process.platform === "darwin" && process.getuid);
const owner = BigInt(process.getuid());
const targets = [["🖼️canvas", 755521n], ["◻️2d", 735412n], ["🔲️pixels", 748099n]] as const;
const pathFor = (module: string) => `🧰️framework/🔨️modules/${module}/📦️packages/🦀️rust`;
let restored = 0;

async function restoreTraversal() {
    for (const [module, inode] of targets) {
        const path = pathFor(module), named = await lstat(path, { bigint: true });
        assert(named.isDirectory() && named.ino === inode && named.uid === owner, `Source identity changed for ${module}`);
        if ((named.mode & 0o777n) !== 0o666n) continue;
        const file = await open(path, constants.O_RDONLY | constants.O_DIRECTORY | constants.O_NOFOLLOW);
        try {
            const held = await file.stat({ bigint: true });
            assert(held.isDirectory() && held.dev === named.dev && held.ino === inode && held.uid === owner);
            if ((held.mode & 0o777n) === 0o666n) {
                await file.chmod(Number(held.mode & 0o7777n) | 0o100);
                console.log(`Restored owner traversal for ${module} at ${new Date().toISOString()}`);
                restored++;
            }
        } finally {
            await file.close();
        }
    }
}

await restoreTraversal();
const args = [
    "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--offload=never", "--",
    "test", "-p", "semio-s-artifact-draw-drawing-editor", "--lib", "demo_then_blank_example_load_settles_two_consecutive_replacements", "--", "--nocapture",
];
const child = Bun.spawn(args, { stdout: "pipe", stderr: "pipe", stdin: "ignore" });
const cancel = () => child.kill("SIGTERM");
process.once("SIGTERM", cancel);
process.once("SIGINT", cancel);
let laneObservedAt: number | undefined;
async function forward(stream: ReadableStream<Uint8Array>, target: NodeJS.WriteStream) {
    const decoder = new TextDecoder();
    let tail = "";
    for await (const chunk of stream) {
        target.write(chunk);
        tail = (tail + decoder.decode(chunk, { stream: true })).slice(-512);
        if (laneObservedAt === undefined && tail.includes("building in lane")) laneObservedAt = Date.now();
    }
}
const streams = Promise.all([forward(child.stdout, process.stdout), forward(child.stderr, process.stderr)]);
try {
    while (child.exitCode === null && (laneObservedAt === undefined || Date.now() - laneObservedAt < 25_000)) {
        const status = await Promise.race([child.exited, Bun.sleep(laneObservedAt === undefined ? 1000 : 100).then(() => null)]);
        if (status !== null) break;
        await restoreTraversal();
    }
    if (restored) console.log(`Restored owner traversal ${restored} times during native verification`);
    process.exitCode = await child.exited;
    await streams;
} finally {
    if (child.exitCode === null) cancel();
    await child.exited;
    process.off("SIGTERM", cancel);
    process.off("SIGINT", cancel);
}
