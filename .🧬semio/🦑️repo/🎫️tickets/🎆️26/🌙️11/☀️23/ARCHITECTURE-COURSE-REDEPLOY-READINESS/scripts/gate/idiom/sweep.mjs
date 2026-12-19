import { launch, geometry, measure, viewports } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const [name, scheme, list] = process.argv.slice(2);
const vp = geometry.viewports.find((v) => v.name === name);
const b = await launch();
const found = await measure(b, vp, scheme, list ? list.split(",") : undefined); await b.close();
for (const e of found) { console.log(`## ${e.screen}: inset ${e.insetCount} contrast ${e.contrastCount} gap ${e.gapCount} frame ${e.frameCount} track ${e.trackCount} target ${e.targetCount} scroll ${e.scrollCount} radius ${e.radiusCount} shadow ${e.shadowCount}: float ${e.floatCount} double ${e.doubleCount} bb ${e.boundingBoxMismatch.length}`); for (const l of [...e.float, ...e.double, ...e.inset, ...e.contrast, ...e.target, ...e.gap, ...e.frame, ...e.scroll, ...e.radius, ...e.shadow]) console.log("  " + l); if (e.boundingBoxMismatch.length) console.log("  BB", e.boundingBoxMismatch.slice(0,2).join(" | ")); }

