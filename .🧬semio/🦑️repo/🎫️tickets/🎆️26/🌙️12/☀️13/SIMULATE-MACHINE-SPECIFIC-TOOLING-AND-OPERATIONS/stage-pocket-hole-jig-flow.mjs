import assert from "node:assert/strict";

const path = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs";
const before = globalThis.pocketJigPrefix?.get(path) ?? await Bun.file(path).text();
const fixture = await Bun.file(new URL("./pocket-hole-jig.json", import.meta.url)).json();
const input = fixture.cases.find(row => row.id === "nominal");
const settings = Object.keys(input.tool);
const snake = field => field.replace(/[A-Z]/g, c => "_" + c.toLowerCase());
const entry = ["entryX", "entryY", "entryZ"];
const retained = " | ProcessMeasure::SlidingMiter { .. }";
assert.equal(before.split(retained).length, 3);
let after = before.replaceAll(retained, retained + " | ProcessMeasure::PocketJigDrill { .. }");
const emit = "        ProcessMeasure::SlidingMiter {";
const read = '        "slidingMiter" =>';
assert.equal(after.split(emit).length, 2);
assert.equal(after.split(read).length, 2);
const pairs = settings.map(key => "(" + JSON.stringify(key) + ", " + snake(key) + ")")
    .concat(entry.map((key, index) => "(" + JSON.stringify(key) + ", &entry[" + index + "])"));
after = after.replace(emit, `        ProcessMeasure::PocketJigDrill { ${settings.map(snake).join(", ")}, entry } => {
            for (key, value) in [${pairs.join(", ")}] {
                params.push(FlowParam { key: key.into(), value: value.to_string() });
            }
        }
` + emit);
const requirePositive = settings.map(key => snake(key) + ": required_positive(" + JSON.stringify(key) + ")?");
const requireEntry = entry.map(key => "required_finite(" + JSON.stringify(key) + ")?");
after = after.replace(read, `        "pocketJigDrill" => {
            if node.params.iter().any(|param| param.key.starts_with("pose")) {
                return Err("pocket jig drill has no pose".into());
            }
            ProcessMeasure::PocketJigDrill {
                ${requirePositive.join(", ")},
                entry: [${requireEntry.join(", ")}],
            }
        }
` + read);
const format = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {stdin: Buffer.from(after), stdout: "ignore", stderr: "pipe"});
assert.equal(format.exitCode, 0, format.stderr.toString());
assert(!Bun.argv.includes("--apply"));
export const plannedEdits = [[path, before, after]];
console.log("Staged pocket jig Flow datum and tool round trip.");
