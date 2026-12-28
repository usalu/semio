import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { z } from "zod";
import { worldRigRestPoseNoticeV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/📍️rest-pose/🟦️.ts";

const cases = z.array(z.object({ rig: z.string(), locale: z.string(), notice: z.string().min(1) })).parse(JSON.parse(await readFile(new URL("./🧪️rig-rest-pose.json", import.meta.url), "utf8")));
const independent = z.string().transform((text) => {
  try { return z.object({ nodes: z.array(z.unknown()) }).safeParse(JSON.parse(text)).success; }
  catch { return false; }
});
for (const row of cases) {
  const german = row.locale.toLowerCase().startsWith("de");
  const message = german ? "Die Ruhepose wird angezeigt. Animation, eingebettete Lichter und Kameras sind nicht aktiv." : "Showing the rest pose. Animation, embedded lights and cameras are not active.";
  const oracle = independent.parse(row.rig) ? message : message + (german ? " Die Animationsdaten sind nicht lesbar." : " The animation data cannot be read.");
  assert.equal(oracle, row.notice);
  assert.equal(worldRigRestPoseNoticeV1(row.rig, row.locale), oracle);
}
