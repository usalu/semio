import type { OpenedActorV1, OpenedArtifactV1, OpenedUiV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🟦️.ts";
import { detailsRowId, detailsControlSelector } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts";

const labels = { en: { create: "Create valid item", wall: "Switch to IFCWALL" }, de: { create: "Gültigen Eintrag erstellen", wall: "Wechseln zu IFCWALL" } } as const;

function scoped(context: OpenedArtifactV1, actor: OpenedActorV1, scope: string): OpenedUiV1 {
  context.signal.throwIfAborted();
  if (!context.spaceId.trim() || !context.documentId.trim() || !scope.trim() || (actor !== "a" && actor !== "b")) throw Error("Scoped actor and shared artifact required");
  return context[actor];
}

/** 🧱 Clicks the actual collection template if it is visibly present; publication is checked by the caller. */
export async function insertVisibleIfcTemplateV1(context: OpenedArtifactV1, actor: OpenedActorV1, scope: string): Promise<void> {
  const ui = scoped(context, actor, scope), key = detailsRowId("/entities") + "-add-template";
  const selector = scope + ' [role="tree"] [data-ui-node-key="' + key + '"]';
  const rows = await ui.observe(selector, ["aria-label"]);
  if (rows.length !== 1 || !rows[0]!.visible || (rows[0]!.attributes["aria-label"] !== labels[context.locale].create && rows[0]!.text.trim() !== labels[context.locale].create)) throw Error("Visible IFC collection template unavailable");
  await ui.click(selector);
}

/** 🔎 Scans host-owned variant slices with the tree's accessible keyboard seek. */
export async function selectVisibleIfcWallV1(context: OpenedArtifactV1, actor: OpenedActorV1, scope: string): Promise<void> {
  const ui = scoped(context, actor, scope), prefix = detailsRowId("/entities/0") + "-variant-";
  const trees = await ui.observe(scope + ' [role="tree"]', ["data-tree-direction"], false);
  if (trees.length !== 1 || !trees[0]!.visible || trees[0]!.attributes["data-tree-direction"] === "up") throw Error("Ascending scoped IFC Details tree required");
  const windowKey = detailsRowId("/entities/0") + "-variants";
  const window = scope + ' [role="tree"] [data-tree-window-key="' + windowKey + '"]';
  const windowAttrs = ["data-tree-window-path", "data-tree-window-total", "data-tree-window-offset", "data-tree-window-length"];
  const rowAttrs = ["data-ui-node-key", "aria-posinset", "aria-setsize"];
  let last = 0, expectedTotal = -1, expectedPath = "";
  for (let step = 0; step < 1000; step++) {
    context.signal.throwIfAborted();
    let slice: { position: number; total: number; key: string; text: string }[] | undefined;
    for (let attempt = 0; attempt < 50; attempt++) {
      context.signal.throwIfAborted();
      const owners = await ui.observe(window, windowAttrs, false);
      if (owners.length !== 1 || !owners[0]!.visible) throw Error("Unique visible IFC variant window required");
      const attrs = owners[0]!.attributes, total = Number(attrs["data-tree-window-total"]), offset = Number(attrs["data-tree-window-offset"]), length = Number(attrs["data-tree-window-length"]);
      if (!attrs["data-tree-window-path"] || (expectedPath && attrs["data-tree-window-path"] !== expectedPath) || !Number.isSafeInteger(total) || total < 1 || total > 10000 || !Number.isSafeInteger(offset) || offset < 0 || !Number.isSafeInteger(length) || length < 1 || offset + length > total || (expectedTotal >= 0 && total !== expectedTotal)) throw Error("Invalid IFC variant window extent");
      if (expectedTotal < 0 && offset !== 0) throw Error("IFC variant scan must start at the first slice");
      expectedTotal = total;
      expectedPath = attrs["data-tree-window-path"]!;
      const rows = await ui.observe(window + ' > [role="treeitem"][data-tree-window-row]', rowAttrs);
      const current = rows.map(row => ({ position: Number(row.attributes["aria-posinset"]), total: Number(row.attributes["aria-setsize"]), key: row.attributes["data-ui-node-key"] ?? "", text: row.text.trim(), visible: row.visible }));
      if (current.length !== length || current.some((row, index) => !row.visible || row.position !== offset + index + 1 || row.total !== total || row.key !== prefix + String(offset + index) + "-row")) throw Error("Invalid mounted IFC variant rows");
      if (current[current.length - 1]!.position > last) { slice = current; break; }
      await new Promise<void>((resolve, reject) => {
        const timer = setTimeout(() => { context.signal.removeEventListener("abort", abort); resolve(); }, 100);
        const abort = () => { clearTimeout(timer); context.signal.removeEventListener("abort", abort); reject(context.signal.reason ?? Error("Cancelled")); };
        context.signal.addEventListener("abort", abort, { once: true });
        if (context.signal.aborted) abort();
      });
    }
    if (!slice) throw Error("IFC variant window did not advance");
    if (last > 0 && slice[0]!.position > last + 1) throw Error("IFC variant window skipped rows");
    const matches = slice.filter(row => row.text === labels[context.locale].wall);
    if (matches.length > 1) throw Error("IFCWALL variant is ambiguous");
    if (matches.length === 1) {
      const key = matches[0]!.key.slice(0, -4);
      await ui.click(scope + ' [role="tree"] [data-ui-node-key="' + key + '"]');
      return;
    }
    last = slice[slice.length - 1]!.position;
    if (last >= expectedTotal) throw Error("IFCWALL variant was not found");
    await ui.press(window + ' > [role="treeitem"][data-tree-window-row][aria-posinset="' + last + '"]', "ArrowDown");
  }
  throw Error("IFC variant scan exceeded its bound");
}

/** 🏷️ Exposes the established Name control selector; it does not assert that a Name exists. */
export function createdIfcNameSelectorV1(scope: string): string {
  if (!scope.trim()) throw Error("Scoped Details window required");
  return scope + " " + detailsControlSelector("/entities/0/args/2/value", "text");
}
