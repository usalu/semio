import { expect, test } from "bun:test";
import cases from "./linked-folder-merge-cases.json";
import { FolderArchivePersistenceV1, FolderReadBackRouteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";

for (const row of cases.cases) test(`linked read-back routes ${row.name} without replacing the live document`, async () => {
  let writes = 0, loads = 0, detaches = 0, seen = 0;
  const persistence = new FolderArchivePersistenceV1(async () => { writes++; });
  const route = new FolderReadBackRouteV1<{ bytes: Uint8Array; members: number }>(persistence);
  await route.absent();
  writes = 0;
  const archive = { bytes: new Uint8Array(row.bytes), members: row.members };
  archive.bytes[0] = 17;
  archive.bytes[archive.bytes.length - 1] = 91;
  const ports = {
    merge: async (value: typeof archive) => {
      expect(value).toBe(archive);
      expect(value.bytes[0]).toBe(17);
      expect(value.bytes[value.bytes.length - 1]).toBe(91);
      expect(value.members).toBe(row.members);
      seen++;
      if (row.merge === "refused") throw new Error("refused");
      return { kind: "merged" as const, merged: row.merged, ahead: row.ahead };
    },
    load: async () => { loads++; return true; },
    cancelled: () => false,
    loading: () => false,
    rest: async () => false,
    detach: async () => { detaches++; },
    history: async () => {},
    refresh: async () => {},
  };
  const outcome = await route.archive(archive, () => true, ports, { revision: 1, archive: async () => archive });
  expect(outcome).toBe(row.outcome);
  expect(seen).toBe(1);
  expect(loads).toBe(row.loads);
  expect(writes).toBe(row.writes);
  expect(detaches).toBe(row.detaches);
});
