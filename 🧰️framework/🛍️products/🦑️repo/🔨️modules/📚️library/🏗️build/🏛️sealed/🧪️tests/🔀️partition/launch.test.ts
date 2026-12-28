import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { acquirePartitionGroupV1, partitionGroupV1, releasePartitionPinV1 } from "../../🔀️partition/📌️retention/🟦️.ts";
import { groupWorldV1 } from "../🧫️fixtures/🧲️group-world.ts";
import cases from "./launch.json" with { type: "json" };

test.each(cases)("$name", ({ sets, required, selected }) => {
  using db = new Database(":memory:");
  const best = db.query<{ kernels: string }, [string, string]>(`
    SELECT json_extract(value, '$.kernels') AS kernels
    FROM json_each(?1) AS entries
    WHERE EXISTS (SELECT 1 FROM json_each(entries.value, '$.kernels') WHERE value = ?2)
    ORDER BY json_array_length(entries.value, '$.kernels') DESC, json_extract(value, '$.stamp') DESC
    LIMIT 1
  `).get(JSON.stringify(sets), required);
  expect(best === null ? null : JSON.parse(best.kernels).sort()).toEqual(selected);
  const world = groupWorldV1();
  try {
    for (const { kernels, stamp } of sets) {
      const door = world.install("door", stamp, "same", stamp.charCodeAt(0));
      const group = partitionGroupV1(door, kernels.map(key => world.install(key, stamp, "same", stamp.charCodeAt(0))));
      const admission = acquirePartitionGroupV1(world.root, "door", kernels, group, world.policy);
      releasePartitionPinV1(world.root, admission.token, world.policy);
    }
    const admit = () => acquirePartitionGroupV1(world.root, "door", ["runtime", "task"], undefined, world.policy, undefined, required);
    if (selected === null) expect(admit).toThrow("no-usable-partition-group-named");
    else {
      const admission = admit();
      try { expect(admission.group.kernels.map(row => row.entry).sort()).toEqual(selected); }
      finally { releasePartitionPinV1(world.root, admission.token, world.policy); }
    }
  } finally { world.dispose(); }
});
