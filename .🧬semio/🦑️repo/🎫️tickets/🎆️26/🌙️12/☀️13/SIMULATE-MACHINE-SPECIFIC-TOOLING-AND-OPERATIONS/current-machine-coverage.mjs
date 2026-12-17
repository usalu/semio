const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions";
const displays = [["concrete", "🧱️concrete"], ["robotic", "🤖️robotic"], ["wood", "🪵️wood"], ["metal", "🔩️metal"]];
const generic = new Set(["discCut", "bladeCut", "pocketCut", "slotCut", "sphereCut", "boreDrill", "boxAttach", "cylinderAttach", "sphereAttach"]);
const recipes = new Map();
const stats = [];
for (const [catalog, dir] of displays) {
    const descriptor = await Bun.file(root + "/" + dir + "/🧩️component/🔣️.json").json();
    const text = descriptor.manifest.topicContributions.find(entry => entry.payload?.machinesJson).payload.machinesJson;
    const machinery = JSON.parse(text);
    const capabilities = machinery.flatMap(machine => machine.capabilities.map(capability =>
        [capability.recipe.recipe, machine.id + "." + capability.id]));
    for (const [recipe, id] of capabilities) {
        const records = recipes.get(recipe) ?? [];
        records.push(catalog + "/" + id);
        recipes.set(recipe, records);
    }
    stats.push([catalog, machinery.length, capabilities.length, capabilities.filter(([recipe]) => generic.has(recipe)).length]);
}
const total = stats.reduce((sum, row) => sum.map((value, i) => value + row[i + 1]), [0, 0, 0]);
const numbers = stats.map(row => "| " + row.join(" | ") + " |").join("\n");
const rows = [...recipes].sort(([a], [b]) => a.localeCompare(b)).map(([recipe, ids]) =>
    "| " + recipe + " | " + ids.length + " | " + (generic.has(recipe) ? "Generic" : "Typed") + " | " + ids.join(", ") + " |").join("\n");
await Bun.write(new URL("./current-machine-coverage.md", import.meta.url), [
    "# Current Installed Machine Coverage",
    "",
    total[0] + " machines expose " + total[1] + " capabilities. " + total[2] + " still use a generic geometry recipe. A typed recipe indicates that the catalogue publishes a named operation and settings. It does not certify that every input range, renderer, or replay path has passed integration.",
    "",
    "| Catalogue | Machines | Capabilities | Generic recipes |",
    "| --- | ---: | ---: | ---: |",
    numbers,
    "",
    "| Recipe | Uses | Contract | Installed capabilities |",
    "| --- | ---: | --- | --- |",
    rows,
    "",
    "The installed counts come from the four live complete descriptors. Run the recipe census to confirm Rust source and packed parity after changing a catalogue.",
    "",
].join("\n"));
console.log(JSON.stringify({total, stats}));

