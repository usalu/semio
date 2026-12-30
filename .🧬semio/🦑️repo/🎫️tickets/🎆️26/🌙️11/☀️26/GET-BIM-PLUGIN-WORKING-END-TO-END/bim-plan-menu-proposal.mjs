import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { createRequire } from "node:module";
const { createTwoFilesPatch } = createRequire(import.meta.url)("diff");
const [ticket, frozen, hostPath, generatedName] = process.argv.slice(2);
const generated = join(ticket, generatedName), objects = join(generated, "sheet-objects");
const sha = value => createHash("sha256").update(value).digest("hex");
const before = readFileSync(join(frozen, hostPath), "utf8");
if (sha(before) !== "4b76c1c94000097e61b3ac32fe52363cf793d85f9e4306f5b0c0337a984f72f5") throw Error("Canvas host preimage changed");
function replace(source, old, next) {
  if (source.split(old).length !== 2) throw Error("Expected unique host anchor: " + old);
  return source.replace(old, next);
}
let after = replace(before, 'import { Surface, useLabel } from "@semio-tech/ui-react";', 'import { Surface, useLabel, type ContextMenuItem } from "@semio-tech/ui-react";');
after = replace(after, 'import { canvasEmptyStateV1, canvasGestureFlagsV1 }', 'import { canvasEmptyStateV1, canvasGestureFlagsV1, canvasSelectedIdsV1 }');
const helper = `/** 🎯️ Projects the local selection only onto the final framework-owned fit row. */
function canvasSelectionMenuItemsV1(items: ContextMenuItem[], selected: boolean): ContextMenuItem[] {
  const last = items[items.length - 1];
  if (!last || last.id !== "canvas.view.fit-selection" || last.disabled === !selected) return items;
  return [...items.slice(0, -1), { ...last, disabled: !selected }];
}

`;
after = replace(after, 'export function Canvas2dHost(', helper + 'export function Canvas2dHost(');
after = replace(after, '  const mounted = !!scene;', '  const menuItems = useMemo(() => contextMenu ? canvasSelectionMenuItemsV1(contextMenu.items, canvasSelectedIdsV1(readLayers()).size > 0) : [], [contextMenu, readLayers, scene?.layersJson]);\n  const mounted = !!scene;');
after = replace(after, '        items={contextMenu?.items ?? []}', '        items={menuItems}');
const digest = sha(after), file = join(objects, digest);
if (!existsSync(file)) writeFileSync(file, after, { flag: "wx" });
if (sha(readFileSync(file)) !== digest) throw Error("Escrow hash mismatch");
const rows = [{ stage: "host", path: hostPath, before: sha(before), after: digest, source: "object" }];
const fragment = JSON.stringify(rows, null, 2) + "\n";
writeFileSync(join(ticket, "bim-plan-menu-fragment-0803.json"), fragment);
writeFileSync(join(ticket, "bim-plan-menu-proposal.patch"), createTwoFilesPatch("a/" + hostPath, "b/" + hostPath, before, after, "", "", { context: 3 }));
console.log(JSON.stringify({ fragment: sha(fragment), rows }));
