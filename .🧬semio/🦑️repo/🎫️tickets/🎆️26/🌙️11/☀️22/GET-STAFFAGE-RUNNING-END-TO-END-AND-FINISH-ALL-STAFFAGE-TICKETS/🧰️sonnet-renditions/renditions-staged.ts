/** 🖼️ Validates every style rendition of the given assets (default: all houses) with validateRendition, without the heavy asset checks. */
import { readFileSync } from "node:fs";
import type { AssetDocument } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, availableStyles, loadStyles, readRendition } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { validateRendition } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";

const ids = process.argv.slice(2);
const root = process.env.CATALOG ?? DEFAULT_CATALOG_ROOT;
const styles = await loadStyles(root);
const houses = ids.length ? ids : (await import("node:fs")).readdirSync(root + "/🏠️houses");
for (const id of houses) {
  const asset = (JSON.parse(readFileSync(root + "/🏠️houses/" + id + "/🔣️.json", "utf8")) as AssetDocument).asset;
  const ok: string[] = [];
  for (const style of (await availableStyles("🏠️houses", id, root)).filter((s) => s !== "realistic")) {
    const doc = await readRendition("🏠️houses", id, style, root);
    const issues = validateRendition(asset, styles.find((l) => l.style.id === style)!.style, doc!.rendition);
    if (issues.length) console.log("✗ " + id + "/" + style + "\n  " + issues.slice(0, 12).map((i) => i.code + " " + i.path + ": " + i.message.en).join("\n  ") + (issues.length > 12 ? "\n  … " + issues.length + " total" : ""));
    else ok.push(style);
  }
  console.log("✓ " + id + ": " + ok.join(","));
}
