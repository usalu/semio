import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { parse as parseGraphQL } from "graphql";
import protobuf from "protobufjs";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const schema = root + "🧬️schema/";
const archive = root + "🚪️io/🪶️sqlite/📸️snapshot/";
const mounted = [
    ["horizontalBandCrosscut", "HorizontalBandCrosscut", "horizontal_band_crosscut", 22, 25, 71, 72],
    ["chainBarCrosscut", "ChainBarCrosscut", "chain_bar_crosscut", 23, 26, 73, 74],
    ["diamondWireCrosscut", "DiamondWireCrosscut", "diamond_wire_crosscut", 24, 27, 75, 76],
    ["coldSawCrosscut", "ColdSawCrosscut", "cold_saw_crosscut", 25, 28, 77, 78],
    ["tableRip", "TableRip", "table_rip", 26, 29, 79, 80],
    ["circularCrosscut", "CircularCrosscut", "circular_crosscut", 27, 30, 81, 82],
    ["slidingMiter", "SlidingMiter", "sliding_miter", 28, 31, 83, 84],
    ["thicknesserPass", "ThicknesserPass", "thicknesser_pass", 29, 32, 85, 86],
    ["jointerPass", "JointerPass", "jointer_pass", 30, 33, 87, 88],
    ["orbitalSand", "OrbitalSand", "orbital_sand", 31, 34, 89, 90],
    ["pocketJigDrill", "PocketJigDrill", "pocket_jig_drill", 32, 35, 91, 92],
    ["wallSawPanel", "WallSawPanel", "wall_saw_panel", 33, 36, 93, 94],
    ["diamondPowerCrosscut", "DiamondPowerCrosscut", "diamond_power_crosscut", 34, 37, 95, 96],
    ["palletizeLayer", "PalletizeLayer", "palletize_layer", 35, 38, 97, 98],
    ["forstnerBore", "ForstnerBore", "forstner_bore", 36, 39, 99, 100],
    ["angleGrinderParting", "AngleGrinderParting", "angle_grinder_parting", 37, 40, 101, 102],
    ["biscuitJoinerSlot", "BiscuitJoinerSlot", "biscuit_joiner_slot", 38, 41, 103, 104],
    ["pillarCounterbore", "PillarCounterbore", "pillar_counterbore", 39, 42, 105, 106],
    ["wallChaserTwinKerf", "WallChaserTwinKerf", "wall_chaser_twin_kerf", 40, 43, 107, 108],
    ["hollowChiselMortise", "HollowChiselMortise", "hollow_chisel_mortise", 41, 44, 109, 110],
    ["curingCompoundSpray", "CuringCompoundSpray", "curing_compound_spray", 42, 45, 111, 112],
];
const file = async name => Bun.file(name).text();
const definition = await Bun.file(schema + "🔣️.json").json();
const native = await file(archive + "🦀️.rs");
const typescript = await file(archive + "🟦️.ts");
const semantic = await file(archive + "🧮️semantic/🦀️.rs");
const tableStart = native.indexOf('const TABLES: &[(&str, usize)] = &[');
const layout = [...native.slice(tableStart, native.indexOf("];", tableStart)).matchAll(/\("([^"]+)",\s*(\d+)\)/g)]
    .map(match => [match[1], Number(match[2])]);
const recipes = await file(root + "🚪️io/🪶️sqlite/🛠️projection/🦀️.rs");
const variantStart = recipes.indexOf("pub fn recipe_variant(");
const dependentStart = recipes.indexOf("pub fn recipe(", variantStart);
const dependentEnd = recipes.indexOf("\nfn text(", dependentStart);
const labels = recipes.slice(variantStart, dependentStart);
const writes = recipes.slice(dependentStart, dependentEnd);
assert(layout.length > 82);
assert(!labels.includes("put(out"));
assert(!writes.includes('=> "'));

const db = new Database(":memory:", { strict: true });
try {
    db.exec(await file(archive + "🗄️.sql"));
    const rows = db.query("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY rowid;").all();
    assert.equal(rows.length, layout.length);
    for (const [slug, name, tableName, measureTag, recipeTag, measureIndex, recipeIndex] of mounted) {
        for (const [union, index, prefix] of [
            ["Process3dMeasure", measureIndex, "measure"], ["Process3dMeasureRecipe", recipeIndex, "recipe"],
        ]) {
            const discriminant = prefix;
            const candidate = definition.$defs[union].oneOf.find(row => row.properties[discriminant].const === slug);
            assert(candidate, slug);
            assert(!Object.hasOwn(candidate.properties, "pose"), slug);
            const expected = "process3_" + prefix + "_" + tableName;
            assert.equal(layout[index][0], expected, slug);
            assert.equal(rows[index].name, expected, slug);
            assert.equal(db.query("SELECT COUNT(*) AS n FROM pragma_table_info(?)").get(expected).n, layout[index][1], slug);
            assert(typescript.includes('"' + expected + '"'), slug);
        }
        assert(labels.includes("MeasureRecipe::" + name + ' { .. } => "' + slug + '"'), slug);
        for (const kind of ["MeasureRecipe", "ProcessMeasure"]) {
            assert(new RegExp(kind + "::" + name + "\\s*\\{").test(semantic), slug + " missing native " + kind + " accounting");
        }
        assert(writes.includes("MeasureRecipe::" + name + " {"), slug);
        assert(new RegExp("put\\(\\s*" + recipeIndex + ",").test(writes), slug);
        for (const scope of ["", "📸️snapshot/"]) {
            const proto = protobuf.parse(await file(schema + scope + "🛰️.proto"));
            for (const [union, tag] of [["Process3dMeasure", measureTag], ["Process3dMeasureRecipe", recipeTag]]) {
                assert.equal(proto.root.lookupType(proto.package + "." + union).fields[slug].id, tag, slug);
            }
            const graph = parseGraphQL(await file(schema + scope + "🔗️.graphql"));
            assert(graph.definitions.some(entry => entry.name?.value === "Process3dMeasure" + name), slug);
            assert(graph.definitions.some(entry => entry.name?.value === "Process3dMeasureRecipe" + name), slug);
        }
    }
} finally {
    db.close();
}
console.log("Verified native emitter placement and SQLite/JSON/GraphQL/Proto identity for " + mounted.length + " mounted machine types");

