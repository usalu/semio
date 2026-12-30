import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import fixture from "./renderer-hosted-contributors.json" with { type: "json" };

const { appContributionCommandV1, contributionCommandArgumentsV1, hostedContributionReceiversV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts"));
test("hosted contributions reach only the loaded app on the current mount", () => {
  const oracle = new Database(":memory:");
  try {
    const expected = oracle.query(`select json_extract(value,'$.instanceId') as id from json_each(?1)
      where instr(json_extract(value,'$.ownerId'), ?2) = 1 and json_type(value,'$.viewState') = 'object'
      and json_extract(value,'$.pluginId') || ':' || json_extract(value,'$.appId') in
        (select value from json_each(?3))`).all(JSON.stringify(fixture.slots),
      fixture.owner.pluginId + ":" + fixture.owner.instanceId + ":", JSON.stringify(fixture.loads));
    const slots = new Map(fixture.slots.map(slot => [slot.key, { ...slot }]));
    const plugins = fixture.loads.map(load => {
      const [pluginId, appId] = load.split(":");
      return { handle: { pluginId }, manifest: { apps: [{ id: appId }] } };
    });
    const admitted = hostedContributionReceiversV1(fixture.owner, slots, plugins);
    expect(expected).toEqual(fixture.accepted.map(id => ({ id })));
    expect(admitted.map(row => row.session.instanceId)).toEqual(fixture.accepted);
    expect(admitted[0].lease.owner).toBe(slots.get("ready"));
    expect(admitted[0].lease.isCurrent()).toBe(true);
    slots.get("ready")!.viewState = { panelJson: "{}" };
    expect(admitted[0].lease.isCurrent()).toBe(false);
    const current = hostedContributionReceiversV1(fixture.owner, slots, plugins);
    expect(current[0].lease.isCurrent()).toBe(true);
    slots.set("ready", { ...slots.get("ready")! });
    expect(current[0].lease.isCurrent()).toBe(false);
    const workshop = appContributionCommandV1({ commands: [{ id: "installWorkshopCatalog", args: [{ id: "entries" }] }] });
    expect(contributionCommandArgumentsV1(workshop, '[{"id":"studio"}]')).toEqual({ entries: [{ id: "studio" }] });
    const architect = appContributionCommandV1({ commands: [{ id: "setContributions", args: [{ id: "pageCount" }] }] });
    expect(contributionCommandArgumentsV1(architect, "[]")).toEqual({ json: "[]", page: 0, pageCount: 1 });
  } finally { oracle.close(); }
});
