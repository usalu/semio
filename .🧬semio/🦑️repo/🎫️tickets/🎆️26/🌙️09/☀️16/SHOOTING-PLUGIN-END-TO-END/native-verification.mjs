import {access, mkdir} from "node:fs/promises";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";

const [mode, entry] = process.argv.slice(2);
if (!entry || !["shooting", "raster", "diagnostic", "frame"].includes(mode)) throw new Error("Specify a verification mode and the verified native repo binary");
const native = resolve(entry);
await access(native);
const ticket = fileURLToPath(new URL(".", import.meta.url));
const output = resolve(ticket, "🗑️generated");
await mkdir(output, {recursive: true});
const log = Bun.file(resolve(output, "native-" + mode + "-" + new Date().toISOString().replaceAll(":", "-") + ".log")).writer();

const engine = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/";
const shooting = "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.toml";
const raster = engine + "🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/📦️packages/🦀️rust/Cargo.toml";
const diagnostic = "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/Cargo.toml";
const frame = engine + "🎯️targets/🧊️wgpu/🧾️frame-transaction/📦️packages/🦀️rust/Cargo.toml";
const jobs = {
    shooting: [shooting, "-p", "semio-s-artifact-shooting-shooting", "-p", "semio-s-artifact-shooting-shooting-shooting", "-p", "semio-s-artifact-shooting-shooting-tests", "--lib", "--test", "preparation_law", "--test", "authoring_law"],
    raster: [raster, "--lib"],
    diagnostic: [diagnostic, "--test", "original-diagnostic"],
    frame: [frame, "--lib", "raster_drain"],
};
await access(jobs[mode][0]);
const child = Bun.spawn([native, "--language=en", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--no-fail-fast", "--manifest-path", ...jobs[mode]], {
    env: {...process.env, SEMIO_REPO_BINARY: native, SEMIO_OFFLOAD: "never"},
    stdout: "pipe", stderr: "pipe", stdin: "inherit"
});
for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => child.kill(signal));
const headline = /^error(?:\[|:)|First failure|test result|^running \d+ tests|FAILED|^\[capacity\].*(admitted|waiting \d+0s)|Compiler partition custody|^Run |^ *Finished |^ *Compiling semio-(?:s-artifact-shooting|renderer-wgpu-raster-decode|renderer-wgpu-frame-transaction|framework-replication-retained)/;
async function watch(stream) {
    const decoder = new TextDecoder();
    let pending = "";
    for await (const chunk of stream) {
        log.write(chunk);
        const lines = (pending + decoder.decode(chunk, {stream: true})).split("\n");
        pending = lines.pop() ?? "";
        for (const line of lines) if (headline.test(line)) console.log(line.slice(0, 1000));
    }
    if (headline.test(pending)) console.log(pending.slice(0, 1000));
}
const [,,code] = await Promise.all([watch(child.stdout), watch(child.stderr), child.exited]);
await log.end();
process.exitCode = code;
