import assert from "node:assert/strict";
import { rename } from "node:fs/promises";

const file = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx";
const original = await Bun.file(file).text();
let source = original;
const replace = (before: string, after: string) => {
  assert.equal(source.split(before).length, 2, before);
  source = source.replace(before, after);
};
replace('    keyboard: "Arrows move the pixel cursor. Shift and arrows extend a selection. Enter or Space paints, fills or selects. Plus, minus and 0 zoom. Middle mouse pans; Space pans except with the lasso. Escape cancels the current gesture or preparation.",', `    keyboard: "Plus, minus and 0 change the zoom. Drag with the middle mouse button to pan. Escape cancels the current gesture.",
    navigate: "Use the arrow keys to pan. Hold Space and drag to pan.",
    cursor: "Use the arrow keys to move the pixel cursor.",
    stamp: "Press Enter or Space to paint a single mark.",
    shape: "Hold Shift and use the arrow keys to extend the shape. Press Enter to select. Hold Space and drag to pan.",
    selectionMerge: "Hold Shift when applying a selection to add to it. Hold Alt, Control or Command to subtract. Hold Shift with one of those keys to intersect.",
    wand: "Press Enter to select matching pixels. Hold Space and drag to pan.",
    bucket: "Press Enter to fill. Hold Space and drag to pan.",
    eyedropper: "Press Enter to sample the color. Hold Space and drag to pan.",`);
replace('    keyboard: "Pfeiltasten bewegen den Pixelcursor. Umschalt und Pfeiltasten erweitern die Auswahl. Eingabe oder Leertaste malt, füllt oder wählt aus. Plus, Minus und 0 zoomen. Die mittlere Maustaste verschiebt die Ansicht; die Leertaste ebenfalls, außer beim Lasso. Escape bricht die aktuelle Geste oder Vorbereitung ab.",', `    keyboard: "Plus, Minus und 0 ändern den Zoom. Ziehen mit der mittleren Maustaste verschiebt die Ansicht. Escape bricht die aktuelle Geste ab.",
    navigate: "Pfeiltasten verschieben die Ansicht. Zum Verschieben beim Ziehen die Leertaste halten.",
    cursor: "Pfeiltasten bewegen den Pixelcursor.",
    stamp: "Eingabe oder Leertaste zeichnet einen einzelnen Punkt.",
    shape: "Umschalt und Pfeiltasten erweitern die Form. Eingabe wählt aus. Zum Verschieben beim Ziehen die Leertaste halten.",
    selectionMerge: "Beim Anwenden einer Auswahl mit Umschalt hinzufügen. Mit Alt, Strg oder Befehl abziehen. Mit Umschalt und einer dieser Tasten die Schnittmenge bilden.",
    wand: "Eingabe wählt passende Pixel aus. Zum Verschieben beim Ziehen die Leertaste halten.",
    bucket: "Eingabe füllt. Zum Verschieben beim Ziehen die Leertaste halten.",
    eyedropper: "Eingabe nimmt die Farbe auf. Zum Verschieben beim Ziehen die Leertaste halten.",`);
replace('  if(!text) return null;\n  return <>', `  if(!text) return null;
  const toolInstructions = tool==="layers"||tool==="hand" ? text.navigate
    : tool==="brush"||tool==="eraser" ? text.stamp
    : tool==="rectangle"||tool==="ellipse" ? text.shape
    : text[tool];
  const selectionInstructions = tool==="rectangle"||tool==="ellipse"||tool==="lasso"||tool==="wand" ? text.selectionMerge : "";
  const editorInstructions = [toolInstructions, selectionInstructions, tool==="layers"||tool==="hand" ? "" : text.cursor, text.keyboard].filter(Boolean).join(" ");
  return <>`);
replace('aria-description={tool==="lasso"?`${text.keyboard} ${text.lasso}`:text.keyboard}', 'aria-description={editorInstructions}');
new Bun.Transpiler({ loader: "tsx" }).transformSync(source);
const digest = (contents: string) => new Bun.CryptoHasher("sha256").update(contents).digest("hex");
console.log(digest(original), digest(source));
if (process.argv.includes("--apply")) {
  assert.equal(process.argv.at(-1), digest(original), "The current source must be reviewed immediately before applying");
  assert.match(original, /tool==="rectangle"\|\|tool==="ellipse"/u);
  const next = import.meta.dir + "/🗑️generated/paint2d-keyboard-help-next.tsx";
  await Bun.write(next, source);
  assert.equal(await Bun.file(file).text(), original, "Live source changed during staging");
  await rename(next, file);
  assert.equal(await Bun.file(file).text(), source);
}
