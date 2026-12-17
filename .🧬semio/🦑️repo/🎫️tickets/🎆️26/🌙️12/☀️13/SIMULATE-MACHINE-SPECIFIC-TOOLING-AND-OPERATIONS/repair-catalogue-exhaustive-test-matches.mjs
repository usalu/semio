import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions";
const paths = ["🪵️wood", "🔩️metal", "🧱️concrete", "🤖️robotic"].map(material =>
    root + "/" + material + "/🧪️tests/🔬️unit/🦀️.rs"
);
const staged = [];
for (const path of paths) {
    const file = Bun.file(path);
    const before = await file.text();
    const start = before.indexOf("fn recipe_parameters(");
    const end = before.indexOf("fn operand_parameter(", start);
    assert(start >= 0 && end > start);
    const redundant = "            for name in recipe_parameters(&capability.recipe) {\n" +
        "                assert!(ids.contains(&name), \"{}.{}: recipe references unknown parameter '{name}'\", machine.id, capability.id);\n" +
        "            }";
    const canonical = "            for (name, unit) in capability.recipe.parameter_requirements() {\n" +
        "                let found = capability.parameters.iter().find(|parameter| parameter.id == name);\n" +
        "                assert_eq!(found.map(|parameter| parameter.unit), Some(unit), \"{}.{}: missing or mismatched recipe parameter '{name}'\", machine.id, capability.id);\n" +
        "            }";
    assert.equal(before.split(redundant).length,2,path);
    const updated = (before.slice(0,start) + before.slice(end)).replace(redundant, () => canonical);
    staged.push([file,before,updated]);
}
const textPath = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs";
const text = Bun.file(textPath);
const source = await text.text();
const anchor = '            semio_s_artifact_process_process3d_model::snapshot::MeasureKind::AngleGrinderParting => "angleGrinderParting",';
assert.equal(source.split(anchor).length,2);
staged.push([text, source, source.replace(anchor, () => anchor +
    '\n            semio_s_artifact_process_process3d_model::snapshot::MeasureKind::BiscuitJoinerSlot => "biscuitJoinerSlot",')]);
for (const [file,before,updated] of staged) {
    const formatted = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {
        stdin: Buffer.from(updated), stdout: "ignore", stderr: "pipe",
    });
    assert.equal(formatted.exitCode,0,formatted.stderr.toString());
    assert.equal(await file.text(),before,file.name);
}
if (Bun.argv.includes("--mount")) {
    for (const [file,before,updated] of staged) {
        assert.equal(await file.text(),before,file.name);
        await Bun.write(file,updated);
    }
}
console.log((Bun.argv.includes("--mount") ? "Mounted " : "Verified ")+staged.length+" catalogue and text-snapshot test repairs.");
