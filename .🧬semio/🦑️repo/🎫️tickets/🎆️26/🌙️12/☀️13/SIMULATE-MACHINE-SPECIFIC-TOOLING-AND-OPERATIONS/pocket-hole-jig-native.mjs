import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";

const root = import.meta.dir;
const fixture = await Bun.file(join(root, "pocket-hole-jig.json")).json();
const output = join(root, "🗑️generated");
const source = join(output, "pocket-hole-native.rs");
const binary = join(output, "pocket-hole-native" + (process.platform === "win32" ? ".exe" : ""));
const rustc = process.argv[2] ?? "rustc";
const number = value => Number.isInteger(value) ? `${value}.0` : String(value);
const array = values => "[" + values.map(value => Array.isArray(value) ? array(value) : number(value)).join(", ") + "]";
const tool = params => Object.entries(params).map(([field, value]) =>
    field.replace(/[A-Z]/g, letter => "_" + letter.toLowerCase()) + ": " + number(value)).join(", ");

const cases = fixture.cases.map(row => {
    const parent = row.from ? fixture.cases.find(entry => entry.id === row.from) : row;
    const input = {...parent, ...row, tool: {...parent.tool, ...row.tool}};
    const expected = row.success
        ? `let plan = result.unwrap_or_else(|fault| panic!("${row.id} {:?} ", fault));
            assert_eq!(plan.main.to, point_on_axis(plan.main.from, plan.axis, plan.main.to));
            assert!(plan.pilot.from[1] < plan.main.to[1]);
            assert!(plan.pilot.to[1] > ${number(input.stock[1][1])});
            assert!(plan.parked_collar.to[1] < plan.collar.from[1]);
            assert_eq!(plan.collar.to, plan.guide.from);
            assert!(plan.guide.radius > plan.guide_inside);
            assert!(plan.pads[0][1][0] < plan.main.from[0] - plan.main.radius);
            let preview = preview::pocket_jig_ghost_lines(&plan);
            assert_eq!(preview.iter().filter(|line| line.role == "pressure-pad").count(), 24);
            assert!(preview.iter().any(|line| line.role == "guide-opening"));
            assert!(preview.iter().any(|line| line.role == "collar-travel"));
            assert!(preview.iter().all(|line| line.from.into_iter().chain(line.to).all(f64::is_finite)));

            ${row.expected ? `
                close(plan.axis, ${array(row.expected.axis)});
                close(plan.main.to, ${array(row.expected.shoulder)});
                close(plan.pilot.to, ${array(row.expected.tip)});
            ` : ""}`
        : `assert_eq!(result.unwrap_err(), PocketJigFault::${row.fault}, "${row.id}");`;
    return `{
        let result = plan_pocket_jig(${array(input.stock)}, ${array(input.entry)}, PocketJig {${tool(input.tool)}}, ${array(input.occupied)});
        ${expected}
    }`;
});
const planner = await Bun.file(join(root, "pocket-hole-jig-planner.rs")).text();
const preview = await Bun.file(join(root, "pocket-hole-jig-preview.rs")).text();
await mkdir(output, {recursive: true});
await Bun.write(source, planner + "\nmod preview {\n" + preview + "\n}\n" + `
fn close(left: [f64; 3], right: [f64; 3]) {
    assert!(left.into_iter().zip(right).all(|(left, right)| (left - right).abs() < 1e-12), "{left:?} {right:?}");
}
fn point_on_axis(origin: [f64; 3], axis: [f64; 3], point: [f64; 3]) -> [f64; 3] {
    let travel: f64 = (0..3).map(|i| (point[i] - origin[i]) * axis[i]).sum();
    let projected = std::array::from_fn(|i| origin[i] + travel * axis[i]);
    close(point, projected);
    point
}
#[test]
fn neutral_fixture() {
` + cases.join("\n") + "\n}\n");
const build = Bun.spawnSync([rustc, "--edition", "2024", "--test", source, "-o", binary], {stdout: "inherit", stderr: "inherit"});
assert.equal(build.exitCode, 0);
const run = Bun.spawnSync([binary], {stdout: "inherit", stderr: "inherit"});
assert.equal(run.exitCode, 0);
console.log("Passed " + cases.length + " neutral pocket-hole jig cases in Rust.");
