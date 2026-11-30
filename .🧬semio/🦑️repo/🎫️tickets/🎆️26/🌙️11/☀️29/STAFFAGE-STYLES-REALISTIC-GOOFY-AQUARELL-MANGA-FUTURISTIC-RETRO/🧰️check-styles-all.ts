import { readFileSync } from "node:fs";
import { assetPathsFromFiles, availableStyles, availableStylesByAsset, DEFAULT_CATALOG_ROOT, loadStyles, readRendition } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { manifestStylesIssues, validateRendition, validateStyle } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";

const root = DEFAULT_CATALOG_ROOT;
const styles = await loadStyles(root);
let problems = 0;
const report = (at: string, issues: readonly { code: string; path: string; message: { en: string } }[]): void => {
  problems += issues.length;
  for (const issue of issues.slice(0, 20)) console.log(`✗ ${at} ${issue.code} ${issue.path}: ${issue.message.en}`);
};
for (const loaded of styles) report(`registry ${loaded.folder}`, validateStyle(loaded.style, loaded.folder));
const manifest = JSON.parse(readFileSync(`${root}/🔣️.json`, "utf8"));
report("manifest", manifestStylesIssues(manifest, await availableStylesByAsset(root)));
let renditions = 0;
for (const entry of await assetPathsFromFiles(root)) {
  const ids = (await availableStyles(entry.categoryFolder, entry.folder, root)).filter((id) => id !== "realistic");
  if (ids.length === 0) continue;
  const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
  for (const id of ids) {
    const style = styles.find((loaded) => loaded.style.id === id)?.style;
    const document = await readRendition(entry.categoryFolder, entry.folder, id, root);
    renditions++;
    if (style === undefined || document === null) { report(`${entry.folder}/${id}`, [{ code: "style-unknown", path: "", message: { en: "no registry or document" } }]); continue; }
    report(`${entry.folder}/${id}`, validateRendition(asset, style, document.rendition));
  }
}
console.log(`styles ${styles.length}, renditions ${renditions}, manifest rows ${manifest.entries.length}, problems ${problems}`);
process.exit(problems ? 1 : 0);
