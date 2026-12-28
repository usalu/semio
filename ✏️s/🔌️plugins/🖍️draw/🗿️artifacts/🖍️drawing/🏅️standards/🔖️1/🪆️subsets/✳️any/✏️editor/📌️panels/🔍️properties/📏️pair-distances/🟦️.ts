/** 📏️ The distances between exactly two selected layers as a sentence; twin of the Rust module. */
import { measureLines, measureSentence, type MeasureWords } from "../../../../🧬️schema/🧮️geometry/🏷️measure-labels/🟦️.ts";

type Box = [number, number, number, number];
/** 🌳️ A layer as the pair rule reads it: its box `[left, top, right, bottom]` in the world. */
export interface PairLayer { readonly id: string; readonly name: string; readonly visible: boolean; readonly box: Box; readonly children?: readonly PairLayer[] }

/** 📦️ The outermost selected layers in selection order; `null` unless there are exactly two, both visible through their groups. */
export function selectedPair(layers: readonly PairLayer[], ids: readonly string[]): [PairLayer, PairLayer] | null {
  const found: { layer: PairLayer; visible: boolean }[] = [];
  const walk = (children: readonly PairLayer[], visible: boolean, inside: boolean): void => {
    for (const layer of children) {
      const shown = visible && layer.visible, chosen = ids.includes(layer.id);
      if (chosen && !inside) found.push({ layer, visible: shown });
      if (layer.children) walk(layer.children, shown, inside || chosen);
    }
  };
  walk(layers, true, false);
  if (found.length !== 2 || !found.every((entry) => entry.visible)) return null;
  const [first, second] = found.map((entry) => entry.layer).sort((left, right) => ids.indexOf(left.id) - ids.indexOf(right.id));
  return [first!, second!];
}

/** ♿️ The sentence from the first selected layer to the second. */
export function pairSentence(layers: readonly PairLayer[], ids: readonly string[], unitFactor: number, unit: string, words: MeasureWords): string | null {
  const pair = selectedPair(layers, ids);
  if (!pair) return null;
  return measureSentence(measureLines(pair[0].box, pair[1].box, [1, 0, 0, 1, 0, 0], unitFactor, unit), pair[1].name.slice(0, 64), words);
}
