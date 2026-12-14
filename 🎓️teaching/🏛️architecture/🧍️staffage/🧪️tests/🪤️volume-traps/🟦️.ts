/** 🪤️ The per-solid trap findings of the volume validator (`volumeTrapIssues`): an open revolve profile closed through the axis (`volume-revolve-implied-closure`), a `taperTo` read as [scale u, scale v] (`volume-taper-uniform`, `volume-taper-degenerate`) and overlapping loft sections (`volume-loft-fold`), one vector each, on the sample figure with the solid added to its 1:50 body. The subject asks the owned validator; shapely (`🐍️.py`) is the oracle.
 *
 * @see ./🐍️.py — the shapely oracle
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/🪤️volume-traps/🔣️.json — the vectors
 */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { volumeTrapIssues } from "../../🔨️modules/🗂️catalog/🧊️volume/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Vector = { name: string; codes: string[]; shell?: boolean; solid: Record<string, unknown> };
const vectors = fixture<{ scale: "50"; solids: Vector[] }>("🪤️volume-traps");
const sample: Asset = fixture<{ asset: Asset }>("👤️sample-figure").asset;
const KINDS = { revolve: ["revolve"], extrude: ["extrude"], loft: ["loft"] } as const;

const withSolid = (v: Vector): Asset => {
  const asset = structuredClone(sample) as any;
  const volume = asset.volumes[vectors.scale];
  const { bone, material, role, tone } = volume.body[0];
  volume.body.push({ id: "trap", bone, material, role, tone, ...structuredClone(v.solid) });
  return asset;
};
const found = (v: Vector) => volumeTrapIssues(withSolid(v));
const codesOf = (kind: keyof typeof KINDS) =>
  Object.fromEntries(
    vectors.solids
      .filter((v) => (KINDS[kind] as readonly string[]).includes(v.solid.kind as string))
      .map((v) => {
        const codes = found(v).map((i) => i.code);
        assert.deepEqual(codes, v.codes, v.name);
        return [v.name, codes];
      }),
  );

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "sample-clean": {
      subject: () => {
        const codes = volumeTrapIssues(sample).map((i) => i.code);
        assert.deepEqual(codes, []);
        return { projection: codes };
      },
    },
    "revolve-closure": { subject: () => ({ projection: codesOf("revolve") }) },
    "taper-factors": { subject: () => ({ projection: codesOf("extrude") }) },
    "loft-fold": { subject: () => ({ projection: codesOf("loft") }) },
    "issue-shape": {
      subject: () => {
        let count = 0;
        for (const v of vectors.solids)
          for (const issue of found(v)) {
            count += 1;
            assert.match(issue.path, new RegExp(`^volumes\\.${vectors.scale}\\.body\\[\\d+\\]`, "u"));
            assert.ok(issue.message.en.length > 20);
            assert.ok(issue.message.de.length > 20);
          }
        return { projection: { findings: count, pathsOk: true, messagesOk: true } };
      },
    },
  },
});
