import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { copyFile, mkdir, rename, rm, stat } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import { createInterface } from "node:readline";
import { Readable } from "node:stream";

const output = join(import.meta.dirname, "🗑️generated");
await mkdir(output, { recursive: true });
const capture = join(output, "held-guest-cargo.json");
const guest = join(output, "held-guest.wasm");
const temporary = guest + ".partial";
const component = "semio-hub-lowpoly-component";
const target = "wasm32-wasip2";
const child = Bun.spawn([
    "repo", "cargo", "--store=shared", "--configuration=release",
    "--parallelism=1", "--hold", "--capture=" + capture, "--",
    "build", "--locked", "--target", target, "--package", component, "--lib",
    "--manifest-path", "🌎️hub/🧩️compositions/💠️lowpoly/🧩️component/📦️packages/🦀️rust/Cargo.toml",
], {
    env: { ...process.env, SEMIO_HOST_CAPACITY: undefined, SEMIO_OFFLOAD: process.env.SEMIO_OFFLOAD ?? "never", CARGO_NET_OFFLINE: "false" },
    stdin: "pipe",
    stdout: "pipe",
    stderr: "inherit",
});

async function checksum(path: string): Promise<string> {
    const hash = createHash("sha256");
    for await (const bytes of createReadStream(path)) hash.update(bytes);
    return hash.digest("hex");
}

let retained = false;
try {
    for await (const line of createInterface({ input: Readable.fromWeb(child.stdout) })) {
        if (!line.includes("semio-cargo-held")) {
            console.log(line);
            continue;
        }
        const held = JSON.parse(line);
        if (held.reason !== "semio-cargo-held" || held.version !== 1) throw Error("Unexpected Cargo hold receipt");
        if (held.status !== 0) break;
        if (typeof held.target !== "string" || !isAbsolute(held.target)) throw Error("Cargo did not report an absolute held target");
        const artifact = join(held.target, target, "release", "semio_hub_lowpoly_component.wasm");
        const expected = await stat(artifact);
        await copyFile(artifact, temporary);
        const sha256 = await checksum(temporary);
        if ((await stat(temporary)).size !== expected.size || sha256 !== await checksum(artifact)) throw Error("Held guest copy did not verify");
        await rename(temporary, guest);
        const result = { version: 1, bytes: expected.size, sha256, target };
        await Bun.write(join(output, "held-guest.json"), JSON.stringify(result, null, 2) + "\n");
        console.log(JSON.stringify(result));
        retained = true;
        break;
    }
} finally {
    child.stdin.end();
    await rm(temporary, { force: true });
}
const status = await child.exited;
process.exitCode = status || Number(!retained);
