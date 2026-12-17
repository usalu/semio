import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";

const root = import.meta.dir;
const fixture = await Bun.file(join(root, "table-rip-cut.json")).json();
const output = join(root, "🗑️generated");
const source = join(output, "table-rip-test.rs");
const binary = join(output, "table-rip-test" + (process.platform === "win32" ? ".exe" : ""));
const rustc = process.argv[2] ?? "rustc";
const number = value => Number.isInteger(value) ? `${value}.0` : String(value);
const array = values => `[${values.map(value => Array.isArray(value) ? array(value) : number(value)).join(", ")}]`;
const fields = params => Object.entries(params).map(([field, value]) =>
    field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase()) + ": " + number(value)).join(", ");
const clauses = fixture.cases.map(row => {
    const parent = row.from ? fixture.cases.find(entry => entry.id === row.from) : row;
    const input = { ...parent, ...row, tool: { ...parent.tool, ...row.tool } };
    const accepted = !row.accepted ? "" : `
        let plan = result.unwrap();
        assert!((plan.removed_volume - ${number(row.expected.removed)}).abs() < 1e-12);
        for ([lo, hi], expected) in plan.pieces.into_iter().zip(${array(row.expected.volumes)}) {
            let volume = (0..3).map(|i| hi[i] - lo[i]).product::<f64>();
            assert!((volume - expected).abs() < 1e-12);
        }`;
    return `{
        let result = plan_rip(${array(input.stock)}, ${input.timber && input.certified},
            RipTool { ${fields(input.tool)} },
            RipPass { station: ${number(input.station)}, fence: ${number(input.fence)}, feed: ${array(input.feed)} },
            &${array(input.occupied)}, 1e-9);
        assert_eq!(result.is_some(), ${row.accepted}, "${row.id}");
        ${accepted}
    }`;
});
const planner = await Bun.file(join(root, "table-rip-planner.rs")).text();
await mkdir(output, { recursive: true });
await Bun.write(source, planner + "\n#[test]\nfn neutral_fixture() {\n" + clauses.join("\n") + "\n}\n");
const build = Bun.spawnSync([rustc, "--edition", "2024", "--test", source, "-o", binary], {
    stdout: "inherit", stderr: "inherit",
});
assert.equal(build.exitCode, 0);
const run = Bun.spawnSync([binary], { stdout: "inherit", stderr: "inherit" });
assert.equal(run.exitCode, 0);

