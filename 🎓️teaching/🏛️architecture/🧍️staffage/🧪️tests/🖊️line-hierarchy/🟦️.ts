/** 🖊️ Subject of the line hierarchy: draws the roles figure at every scale and hands the drawn layers to the python-jsonschema oracle, which judges every outline stroke against the pen table.
 * @see ./🥒️.feature
 * @see ./🐍️.py — the oracle */
import { readFileSync } from "node:fs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { defaultDepictionOptions, depict } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { rolesState } from "../../🧫️fixtures/🧱️synthetic-figure/🟦️.ts";

type Weights = Record<string, number | null>;
const table = (JSON.parse(readFileSync(new URL("../../🧫️fixtures/🖊️line-hierarchy/🔣️.json", import.meta.url), "utf8")) as { scales: Record<string, Weights> }).scales;
const ROLES = ["body", "detail", "texture", "glazing"] as const;
const sceneAt = (denominator: string) => depict(rolesState(Number(denominator)), defaultDepictionOptions("realistic", "light-line", "en", Number(denominator)));
const dump = (denominator: string) => sceneAt(denominator).layers.map((layer) => ({ id: layer.id, items: layer.items.map((item) => ({ kind: item.kind, id: item.id, ...(item.kind === "path" && item.stroke ? { stroke: { widthMm: item.stroke.widthMm } } : {}) })) }));
const raw = () => JSON.stringify(Object.fromEntries(Object.keys(table).map((denominator) => [denominator, dump(denominator)])));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "pen-table": {
      subject: () => ({
        raw: raw(),
        projection: Object.fromEntries(Object.keys(table).map((denominator) => [denominator, Object.fromEntries(ROLES.map((role) => {
          if (role === "detail" && Number(denominator) > 200) return [role, null];
          const layer = sceneAt(denominator).layers.find((l) => l.id === role);
          const widths = new Set((layer?.items ?? []).flatMap((i) => (i.kind === "path" && i.id.startsWith("outline:") && i.stroke ? [i.stroke.widthMm] : [])));
          return [role, widths.size === 0 ? null : widths.size === 1 ? [...widths][0]! : "mixed"];
        }))])),
      }),
    },
    "ground-line": {
      subject: () => ({
        raw: raw(),
        projection: Object.fromEntries(Object.keys(table).map((denominator) => {
          const ground = sceneAt(denominator).layers.find((l) => l.id === "ground")!.items[0]!;
          return [denominator, ground.kind === "path" ? (ground.stroke?.widthMm ?? null) : null];
        })),
      }),
    },
  },
});
