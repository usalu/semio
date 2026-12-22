import {join, resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {spawnSync} from "node:child_process";
import {readRustSourceClosureV1, rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = resolve(process.argv[2] ?? process.cwd());
const repo = process.env.SEMIO_REPO_BINARY ?? join(process.env.HOME, ".local/bin/repo");
const rustc = process.env.SEMIO_SOURCE_BUDGET_RUSTC;
const command = rustc ? [rustc] : [repo, "--language=en", "tools", "exec", "--light", "rustc", "--"];
const target = spawnSync(command[0], [...command.slice(1), "--print", "cfg", "--target", "wasm32-unknown-unknown"], {timeout: 10000});
if (target.status !== 0) throw target.error ?? Error(target.stderr.toString());
const cfg = target.stdout.toString().trim().split("\n").map(row => row.replace(/=(".*")$/u, (_, value) => "=" + JSON.parse(value)));
const engine = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const owners = {
    "scene-state": join(engine, "🎯️targets/🧊️wgpu/🎭️scene-state"),
    "shell-actions": join(engine, "🎯️targets/🧊️wgpu/🔀️shell-actions"),
    "shell-window-actions": join(engine, "🎯️targets/🧊️wgpu/🪝️shell-window-actions"),
    "failure-owner": "🧰️framework/🔨️modules/🚪️io/⏱️failure-owner",
    "app-declaration": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app",
    "typed-operations": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations",
    "raster-decode": join(engine, "🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode"),
};
for (const [owner, directory] of Object.entries(owners)) {
    const source = await readRustSourceClosureV1(
        [join(root, directory, "🦀️.rs")], root, cfg,
        async path => {
            try { return await readFile(path); }
            catch (error) { if (error.code === "ENOENT") return null; throw error; }
        },
        {manifestDirectory: join(root, directory, "📦️packages/🦀️rust"), generated: () => undefined},
    );
    console.log(JSON.stringify({owner, target: "wasm32-unknown-unknown", ...rustSourceCountsV1(source)}));
}
