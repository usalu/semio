import assert from "node:assert/strict";
import { readFileSync as read } from "node:fs";
import { test } from "node:test";

const fixture = JSON.parse(read("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/../🧬️schema/🧾️domain/🧪️tests/🔬️unit/mesh-topology.json", "utf8"));
test("identical vertex buffers with opposite face winding have separate preview cache identities", () => {
    const area = (indices) => {
        const [a, b, c] = indices.map(i => fixture.positions.slice(i * 3, i * 3 + 2));
        return (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    };
    assert.deepEqual(fixture.topologies.map(area), [1, -1]);
    const meshIdentity = read("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/../🧬️schema/🧾️domain/🧊️rich.rs", "utf8").match(/fn inline_identity\([\s\S]*?\n\}/u)?.[0];
    assert.ok(meshIdentity?.includes("indices.hash(&mut hasher)") || meshIdentity?.includes("(positions.len(), normals.len(), indices).hash(&mut hasher)"));
});
