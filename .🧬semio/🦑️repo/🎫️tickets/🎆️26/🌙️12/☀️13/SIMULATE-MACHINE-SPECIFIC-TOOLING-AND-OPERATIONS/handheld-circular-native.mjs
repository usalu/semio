import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";

const root = import.meta.dir;
const fixture = await Bun.file(join(root, "handheld-circular-crosscut.json")).json();
const output = join(root, "🗑️generated");
const source = join(output, "handheld-circular-test.rs");
const binary = join(output, "handheld-circular-test" + (process.platform === "win32" ? ".exe" : ""));
const rustc = process.argv[2] ?? "rustc";
const number = value => Number.isInteger(value) ? `${value}.0` : String(value);
const array = values => `[${values.map(value => Array.isArray(value) ? array(value) : number(value)).join(", ")}]`;
const fields = params => Object.entries(params).map(([field, value]) =>
    field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase()) + ": " + (Array.isArray(value) ? array(value) : number(value))).join(", ");

const clauses = fixture.cases.map(row => {
    const parent = row.from ? fixture.cases.find(entry => entry.id === row.from) : row;
    const input = { ...parent, ...row, settings: { ...parent.settings, ...row.settings } };
    const accepted = !row.accepted ? "" : `
        let plan = result.unwrap();
        assert!((plan.removed_volume - ${number(row.expected.removed)}).abs() < 1e-12);
        assert!(plan.blade_centers[1][1] > plan.blade_centers[0][1]);
        for (outline, expected) in plan.sections.into_iter().zip(${array(row.expected.pieces)}) {
            let doubled_area = outline.into_iter().zip(outline.into_iter().cycle().skip(1))
                .map(|([x, z], [next_x, next_z])| x * next_z - next_x * z).sum::<f64>();
            let volume = doubled_area.abs() / 2.0 * ${number(input.stock[1][1] - input.stock[0][1])};
            assert!((volume - expected).abs() < 1e-12);
        }`;
    return `{
        let result = plan_circular_crosscut(${array(input.stock)}, ${input.certifiedTimber},
            CircularTool { ${fields(input.settings)} },
            CircularPass { station: ${number(input.station)}, feed: ${array(input.feed)} },
            &${array(input.occupied)}, 1e-9);
        assert_eq!(result.is_some(), ${row.accepted}, "${row.id}");
        ${accepted}
    }`;
});
const planner = await Bun.file(join(root, "handheld-circular-planner.rs")).text();
await mkdir(output, { recursive: true });
await Bun.write(source, planner + "\n#[test]\nfn neutral_fixture() {\n" + clauses.join("\n") + "\n}\n");
const build = Bun.spawnSync([rustc, "--edition", "2024", "--test", source, "-o", binary], {
    stdout: "inherit", stderr: "inherit",
});
assert.equal(build.exitCode, 0);
const run = Bun.spawnSync([binary], { stdout: "inherit", stderr: "inherit" });
assert.equal(run.exitCode, 0);

