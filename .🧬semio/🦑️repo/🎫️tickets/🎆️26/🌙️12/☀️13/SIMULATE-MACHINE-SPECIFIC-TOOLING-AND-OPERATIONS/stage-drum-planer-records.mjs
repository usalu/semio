import assert from "node:assert/strict";

const readSource = path => globalThis.drumPlanerMiterPrefix?.get(path) ?? Bun.file(path).text();
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/";
const subset = root + "🏅️standards/🔖️1/🪆️subsets/✳️any/";
const schema = subset + "🧬️schema/";
const fixture = await Bun.file(new URL("./drum-planer-pass.json", import.meta.url)).json();
const contract = await Bun.file(new URL("./drum-planer-contract.json", import.meta.url)).json();
const snake = field => field.replace(/[A-Z]/g, character => "_" + character.toLowerCase());
const variants = contract.variants.map(descriptor => {
    const input = fixture.cases.find(row => row.id === descriptor.fixtureId);
    const entries = Object.entries(input.tool);
    const recipe = entries.filter(([field]) => !descriptor.authored.includes(field));
    return { ...descriptor, input, entries, recipe };
});
const plans = [];

function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
async function edit(path, action) {
    const before = await readSource(path);
    plans.push([path, before, action(before)]);
}
function append(before, term, lines) {
    const index = before.split("\n").find(line => line.trimStart().startsWith(term));
    return patch(before, index, index + "\n" + lines.join("\n"));
}
const declare = (entries, type) => entries.map(([field, value]) => snake(field) + ": "
    + (Array.isArray(value) ? "[" + type + "; " + value.length + "]" : type)).join(", ");
const bindings = entries => entries.map(([field]) => snake(field)).join(", ");
const triples = entries => entries.flatMap(([field, value]) => {
    const name = snake(field);
    return Array.isArray(value) ? value.map((_, i) => "&" + name + "[" + i + "]") : [name];
});

await edit(schema + "📸️snapshot/📐️document-records/🦀️.rs", before => {
    let source = append(before, "CircularCrosscut {", variants.map(variant =>
        "    /// 🪵️ Preserves the resolved " + variant.kind + " tool, support fixture and complete feed.\n"
        + "    " + variant.kind + " { " + declare(variant.entries, "f64") + ", feed: [f64; 2] },"));
    source = append(source, "ProcessMeasure::CircularCrosscut { .. } => \"circularCrosscut\"",
        variants.map(variant => '            ProcessMeasure::' + variant.kind + ' { .. } => "' + variant.slug + '",'));
    const touch = " | ProcessMeasure::CircularCrosscut { .. }";
    return patch(source, touch, touch + variants.map(variant => " | ProcessMeasure::" + variant.kind + " { .. }").join(""));
});
await edit(schema + "📸️snapshot/🪚️machines-and-catalogs/🦀️.rs", before => {
    let source = append(before, "CircularCrosscut,", variants.map(variant => "    " + variant.kind + ","));
    source = append(source, "CircularCrosscut {", variants.map(variant =>
        "    /// 🛠️ Identifies the installed cutter block and " + variant.kind + " supports.\n"
        + "    " + variant.kind + " { " + declare(variant.recipe, "String") + " },"));
    source = append(source, "Self::CircularCrosscut {", variants.map(variant =>
        "            Self::" + variant.kind + " { " + bindings(variant.recipe) + " } => vec!["
        + triples(variant.recipe).map(field => "(" + field + ", Length)").join(", ") + "],"));
    return append(source, "MeasureRecipe::CircularCrosscut { .. } => MeasureKind::CircularCrosscut",
        variants.map(variant => "            MeasureRecipe::" + variant.kind + " { .. } => MeasureKind::" + variant.kind + ","));
});
await edit(root + "🔨️modules/🏠️host/🧰️owned/📏️envelope/🦀️.rs", before => {
    const touch = " | ProcessMeasure::CircularCrosscut { .. }";
    const source = patch(before, touch, touch + variants.map(variant => " | ProcessMeasure::" + variant.kind + " { .. }").join(""));
    return append(source, "MeasureRecipe::CircularCrosscut {", variants.map(variant =>
        "        MeasureRecipe::" + variant.kind + " { " + bindings(variant.recipe) + " } => return [" + triples(variant.recipe).join(", ")
        + "].iter().try_fold(0usize, |bytes, part| Ok(bytes.saturating_add(process3d_text_bytes(part)?))),"));
});
await edit(schema + "💡️inferences/🦀️.rs", before => {
    const source = append(before, "MeasureRecipe::CircularCrosscut {", variants.map(variant => {
        const parameters = variant.entries.map(([field, value]) => {
            const name = snake(field);
            if (variant.authored.includes(field)) return name + ": 0.0";
            if (variant.signed.includes(field)) return name + ": [-value(&" + name + "[0]), value(&" + name + "[1])]";
            if (Array.isArray(value)) return name + ": " + name + ".each_ref().map(|id| value(id))";
            return name + ": value(" + name + ")";
        });
        return "        MeasureRecipe::" + variant.kind + " { " + bindings(variant.recipe) + " } => ProcessMeasure::" + variant.kind
            + " { " + parameters.join(", ") + ", feed: [0.0; 2] },";
    }));
    const branch = "ProcessMeasure::CircularCrosscut { .. }";
    assert.equal(source.split(branch).length, 4);
    return source.replaceAll(branch, branch + variants.map(variant => " | ProcessMeasure::" + variant.kind + " { .. }").join(""));
});
assert(!Bun.argv.includes("--apply"));
console.log("Verified native thicknesser and jointer records across " + plans.length + " paths");
export { plans as plannedEdits };

