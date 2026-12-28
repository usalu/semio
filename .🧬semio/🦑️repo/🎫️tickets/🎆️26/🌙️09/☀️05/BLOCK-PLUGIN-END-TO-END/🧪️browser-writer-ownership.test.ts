import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️browser-writer-ownership.json" with { type: "json" };
import { createBrowserDocumentWritersV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/🎟️writers/🟦️.ts";

type Binding = Parameters<Parameters<ReturnType<typeof createBrowserDocumentWritersV1>["open"]>[3]>[0];

test("one live writer per document epoch, with exact release and rollover", async () => {
  for (const row of fixture) {
    const oracle = new Database(":memory:");
    try {
      oracle.exec("CREATE TABLE owners (document TEXT PRIMARY KEY, epoch INTEGER NOT NULL, owner INTEGER NOT NULL)");
      const insert = oracle.query("INSERT OR IGNORE INTO owners VALUES ('block', ?, ?)");
      insert.run(7, 1);
      oracle.query("DELETE FROM owners WHERE epoch <> ?").run(row.secondEpoch);
      expect(insert.run(row.secondEpoch, 2).changes === 1).toBe(row.secondAttaches);
      expect(oracle.query("SELECT owner FROM owners").get()).toEqual({ owner: row.currentOwner });
    } finally {
      oracle.close();
    }

    let epoch: number | undefined = 7, releases = 0;
    const tab = {
      claim: async () => ({ role: "editor" as const, epoch: epoch! }),
      epoch: () => epoch,
      release: () => { releases++; epoch = undefined; },
    };
    const writers = createBrowserDocumentWritersV1(async () => tab);
    const first = { handle: {}, instanceId: 1 }, second = { handle: {}, instanceId: 2 };
    const signal = new AbortController().signal;
    let firstBinding: Binding | undefined, secondBinding: Binding | undefined;
    await writers.open("block", first, signal, async binding => { firstBinding = binding; return true; });
    epoch = row.secondEpoch;
    const receipt = await writers.open("block", second, signal, async binding => { secondBinding = binding; return true; });
    expect(receipt !== null).toBe(row.secondAttaches);
    expect(writers.binding("block", row.currentOwner === 1 ? first : second).epoch).toBe(row.secondEpoch);
    expect(writers.binding("block", row.currentOwner === 1 ? second : first).epoch).toBeUndefined();
    await writers.releaseIfUnused(tab, "block");
    expect(releases).toBe(row.releases[0]);
    await writers.releaseIfUnused(tab, "block", 3);
    expect(releases).toBe(row.releases[1]);
    await writers.release(secondBinding ?? firstBinding!);
    expect(releases).toBe(row.releases[2]);
  }
});

test("only the unbound claim at the expected epoch can be released", async () => {
  let epoch: number | undefined = 19, releases = 0;
  const tab = {
    claim: async () => ({ role: "editor" as const, epoch: epoch! }),
    epoch: () => epoch,
    release: () => { releases++; epoch = undefined; },
  };
  const writers = createBrowserDocumentWritersV1(async () => tab);
  await writers.releaseIfUnused(null, "block", 19);
  await writers.releaseIfUnused(tab, "block", 18);
  const former = writers.releaseIfUnused(tab, "block", 19);
  epoch = 20;
  await former;
  expect(releases).toBe(0);
  await writers.releaseIfUnused(tab, "block", 20);
  expect(releases).toBe(1);
  await writers.releaseIfUnused(tab, "block", 20);
  expect(releases).toBe(1);
});
