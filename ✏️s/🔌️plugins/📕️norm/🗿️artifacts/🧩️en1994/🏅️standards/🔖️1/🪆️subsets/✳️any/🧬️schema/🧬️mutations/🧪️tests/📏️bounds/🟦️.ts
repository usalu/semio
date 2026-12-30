/** 📏️ Every numeric change of the EN 1994 mutations carries exactly the bounds of the snapshot field it writes. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import snapshot from "../../../📸️snapshot/🔣️.json";

type Rule = { type?: string; minimum?: number; exclusiveMinimum?: number; maximum?: number };
type Body = { properties?: Record<string, Rule> };

const LEAVES = new URL("../../", import.meta.url);
const DEFINITIONS = snapshot.$defs as unknown as Record<string, Body>;
const OWNERS: readonly (readonly [string, string])[] = [
  ["change-beam-action-", "CharacteristicAction"],
  ["change-beam-sheeting-", "ProfiledSheeting"],
  ["change-beam-steel-", "SteelSection"],
  ["change-beam-", "CompositeBeam"],
  ["change-slab-action-", "SlabAction"],
  ["change-slab-sheeting-", "ProfiledSheeting"],
  ["change-slab-", "CompositeSlab"],
  ["change-column-action-", "ColumnAction"],
  ["change-column-", "CompositeColumn"],
  ["change-placement-", "Placement"],
  ["change-stud-", "Stud"],
];
const bounds = ({ minimum, exclusiveMinimum, maximum }: Rule): Rule => ({ minimum, exclusiveMinimum, maximum });
const owner = (kind: string): Body => {
  const name = OWNERS.find(([prefix]) => kind.startsWith(prefix))?.[1];
  return name === undefined ? (snapshot as unknown as Body) : DEFINITIONS[name];
};

test("EN1994 numeric changes carry the bounds of the snapshot field they write", () => {
  let compared = 0;
  for (const folder of readdirSync(LEAVES).filter((name) => name.includes("change-"))) {
    const kind = folder.slice(folder.indexOf("change-"));
    const leaf = JSON.parse(readFileSync(new URL(`${encodeURIComponent(folder)}/${encodeURIComponent("🧬️schema")}/${encodeURIComponent("🔣️.json")}`, LEAVES), "utf8")) as Body;
    for (const [key, rule] of Object.entries(leaf.properties ?? {}).filter(([key, rule]) => key.startsWith("new") && rule.type === "number")) {
      const field = key.charAt(3).toLowerCase() + key.slice(4);
      const written = owner(kind).properties?.[field];
      expect(written, `${kind}.${field}`).toBeDefined();
      expect({ kind, ...bounds(rule) }).toEqual({ kind, ...bounds(written as Rule) });
      compared += 1;
    }
  }
  expect(compared).toBe(80);
});
