import { expect, test } from "bun:test";
import Ajv from "ajv";
import { playSiteSelectionV1 } from "../🟦️.ts";
import sites from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };
import catalog from "../../🔣️.json" with { type: "json" };
import catalogSchema from "../../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

test("a build selects the authored grid or exactly one standalone site", () => {
  for (const row of fixture.selections) {
    const selected = playSiteSelectionV1(fixture.catalog, fixture.sites, row.id ?? undefined);
    expect({ standalone: selected.standalone, host: selected.host, title: selected.title, panes: selected.groups.flatMap(group => group.panes.map(pane => pane.variant)) }).toEqual({ standalone: row.standalone, host: row.host, title: row.title, panes: row.panes });
  }
  for (const row of fixture.refusals) expect(() => playSiteSelectionV1(fixture.catalog, fixture.sites, row.id)).toThrow(row.error);
});

test("every published site is a valid runtime catalog and the default stays the authored one", () => {
  const validate = new Ajv({ strict: false }).compile(catalogSchema);
  expect(playSiteSelectionV1(catalog, sites, undefined).groups).toBe(catalog.groups);
  for (const id of Object.keys(sites)) {
    const selected = playSiteSelectionV1(catalog, sites, id);
    expect(validate({ ...catalog, host: selected.host, groups: selected.groups }), JSON.stringify(validate.errors)).toBe(true);
  }
});
