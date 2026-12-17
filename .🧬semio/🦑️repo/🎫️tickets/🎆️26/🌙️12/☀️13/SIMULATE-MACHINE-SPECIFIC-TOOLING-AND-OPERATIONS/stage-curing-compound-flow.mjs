import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/";
const paths = ["🔀️flow-and-scene-converters/🦀️.rs", "🔀️flow-steps/🦀️.rs"].map(path => root + path);
const [beforeScene, beforeFlow] = await Promise.all(paths.map(path => globalThis.curingCompoundPrefix?.get(path) ?? readDisk(path,"utf8")));
const fixture = await Bun.file(import.meta.dir + "/curing-compound-spray.json").json();
const bindings = Object.keys(fixture.setup);
const snake = field => field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase());
const names = bindings.map(snake);
const once = (source, anchor, next) => {
    assert(anchor);
    assert.equal(source.split(anchor).length,2,anchor);
    return source.replace(anchor, () => next);
};
const scene = beforeScene.replaceAll(" | ProcessMeasure::BiscuitJoinerSlot { .. }", " | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::CuringCompoundSpray { .. }");
assert.notEqual(scene,beforeScene);
const writeAnchor = beforeFlow.split("\n").find(line => line.trimStart().startsWith("ProcessMeasure::BiscuitJoinerSlot {") && line.includes("=>"));
const amounts = bindings.flatMap(field => field === "chassisSize" ?
    ["X", "Y", "Z"].map((axis,index) => '("chassis' + axis + '", chassis_size[' + index + '])') :
    ['("' + field + '", *' + snake(field) + ')']);
const datum = ["X", "Y", "Z"].map((axis,index) => '("datum' + axis + '", datum[' + index + '])');
const writer = "        ProcessMeasure::CuringCompoundSpray { " + [...names, "datum", "surface_ready"].join(", ") + " } => {\n" +
    "            for (key, value) in [" + [...amounts, ...datum].join(", ") + "] {\n" +
    "                params.push(FlowParam { key: key.into(), value: value.to_string() });\n" +
    "            }\n" +
    '            params.push(FlowParam { key: "surfaceReady".into(), value: surface_ready.to_string() });\n' +
    "        }\n";
const readAnchor = '        "biscuitJoinerSlot" => {';
const readTarget = bindings.map(field => {
    if (field === "delay") return "delay";
    if (field === "chassisSize") return 'chassis_size: [required_positive("chassisX")?, required_positive("chassisY")?, required_positive("chassisZ")?]';
    return snake(field) + ': required_positive("' + field + '")?';
});
const reader = '        "curingCompoundSpray" => {\n' +
    '            if node.params.iter().any(|entry| entry.key.starts_with("pose")) { return Err("Curing compound spray has no pose".into()); }\n' +
    '            let delay = required_finite("delay")?;\n' +
    '            if delay < 0.0 { return Err("invalid application delay".into()); }\n' +
    '            let surface_ready = match single("surfaceReady")? { "true" => true, "false" => false, _ => return Err("invalid surfaceReady".into()) };\n' +
    "            ProcessMeasure::CuringCompoundSpray { " + [...readTarget,
        'datum: [required_finite("datumX")?, required_finite("datumY")?, required_finite("datumZ")?]', "surface_ready"].join(", ") + " }\n" +
    "        }\n";
const flow = once(once(beforeFlow,writeAnchor,writer+writeAnchor),readAnchor,reader+readAnchor);
const edits = [[paths[0], beforeScene, scene], [paths[1], beforeFlow, flow]];
for (const [path,,value] of edits) {
    const fmt = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {
        stdin: Buffer.from(value), stdout: "ignore", stderr: "pipe",
    });
    assert.equal(fmt.exitCode,0,path + " " + fmt.stderr.toString());
}
export const plannedEdits = edits;
console.log("Curing Compound Flow carries the datum, surface observation and metered settings.");
