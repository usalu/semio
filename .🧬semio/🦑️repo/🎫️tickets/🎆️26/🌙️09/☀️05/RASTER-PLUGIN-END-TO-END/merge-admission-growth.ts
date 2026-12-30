/** 🧮️ Counts layer-id reads in the maintained TypeScript twin of native merge selection. */
import { mergeSet, type MergeNode } from "../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧲️merge-layers/🪢️selection/🟦️.ts";
for (const count of [64, 256, 1024]) {
  let reads = 0;
  const ids = Array.from({length: count}, (_, i) => `layer-${i}`);
  const layers: MergeNode[] = ids.map(id => ({ get id() { reads++; return id; } }));
  const result = mergeSet(layers, ids);
  if (result.removed.length !== count || reads < count * count / 2) throw new Error(`unexpected work for ${count}: ${reads}`);
  console.log(JSON.stringify({layers: count, idReads: reads, removed: result.removed.length}));
}
