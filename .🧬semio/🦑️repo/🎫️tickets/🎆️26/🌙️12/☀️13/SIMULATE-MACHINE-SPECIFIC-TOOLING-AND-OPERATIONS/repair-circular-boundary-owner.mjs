import assert from "node:assert/strict";
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛠️machine-planning/";
const changes = [
    ["🪚️circular/🦀️.rs", '\n\n#[path = "🧱️boundary/🦀️.rs"]\nmod boundary;\npub use boundary::circular_crosscut_remainders;\n', "\n"],
    ["🪚️circular/🧱️boundary/🦀️.rs", "use super::CircularPlan;", "use process3d_cut_plans::circular::CircularPlan;"],
    ["🦀️.rs", "pub use process3d_cut_plans::circular;", `#[path = "🪚️circular/🧱️boundary/🦀️.rs"]
mod circular_boundary;

pub mod circular {
    pub use super::circular_boundary::circular_crosscut_remainders;
    pub use process3d_cut_plans::circular::{
        CircularPass, CircularPlan, CircularTool, circular_approach, plan_circular_crosscut,
    };
}`],
];
const edits = [];
for (const [path, anchor, replacement] of changes) {
    const file = Bun.file(root + path);
    const before = await file.text();
    assert.equal(before.split(anchor).length,2,path);
    const after = before.replace(anchor,() => replacement);
    const fmt = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {
        stdin: Buffer.from(after), stdout: "ignore", stderr: "pipe",
    });
    assert.equal(fmt.exitCode,0,fmt.stderr.toString());
    edits.push([file,before,after]);
}
for (const [file,before,after] of edits) {
    assert.equal(await file.text(),before,file.name);
    await Bun.write(file,after);
}
console.log("Restored B-Rep boundary ownership outside the independent cut planner.");
