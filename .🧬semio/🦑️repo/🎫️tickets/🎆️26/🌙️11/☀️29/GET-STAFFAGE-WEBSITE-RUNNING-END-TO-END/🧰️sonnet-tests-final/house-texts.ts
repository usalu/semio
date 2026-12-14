#!/usr/bin/env repo
/** 🏠️ Counts the turned texts of every house drawing at every authored scale; `repo ./house-texts.ts`. */
import { readdirSync } from "node:fs";
import { modelDrawing } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { drawingsAt } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🏛️drawing/🟦️.ts";
import { authoredScales, catalog } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️three-views/🟦️.ts";
for (const id of readdirSync("/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses")) {
  const asset = catalog([id])[0];
  if (asset === undefined) continue;
  for (const scale of authoredScales(asset)) {
    for (const drawing of drawingsAt(asset, scale)) {
      const scene = modelDrawing(asset, scale, drawing.id, { language: "en" });
      const texts = scene.layers.flatMap((layer) => layer.texts);
      const turned = texts.filter((text) => text.rotationDeg !== undefined);
      if (turned.length > 0) console.log(JSON.stringify({ id, scale, drawing: drawing.id, texts: texts.length, turned: turned.length, angles: [...new Set(turned.map((text) => text.rotationDeg))] }));
    }
  }
}
