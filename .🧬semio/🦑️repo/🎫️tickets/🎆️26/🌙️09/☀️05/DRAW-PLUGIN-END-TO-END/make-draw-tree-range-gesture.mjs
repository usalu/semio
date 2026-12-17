import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname } from "node:path";

const range = JSON.parse(await readFile(".cache/drtx/stage.json", "utf8"));
const hot = JSON.parse(await readFile(".cache/treehot/stage.json", "utf8"));
const tree = Object.keys(hot.bases)[0];
const data = tree.replace(/[^/]+$/, "📋️data/🟦️.ts");
const interpreter = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter";
const nodeTree = interpreter + "/🧱️node-tree/🟦️.tsx";
const context = interpreter + "/🧷️interpreter-context/🟦️.ts";
const rangeSource = Object.keys(range.bases).find((path) => path.endsWith("🟦️.ts"));
const gesture = rangeSource.replace(/[^/]+$/, "🕹️gesture/🟦️.ts");
const stage = ".cache/drgs";
const stageTree = stage + "/tree/";
const priorTree = await readFile(tree, "utf8");
if (sha(priorTree) !== hot.bases[tree]) throw new Error("Tree hotpath stage needs a fresh base");
const inputs = new Map(await Promise.all([tree, data, nodeTree, context].map(async (path) => [path, await readFile(path, "utf8")])));

function sha(source) {
  return new Bun.CryptoHasher("sha256").update(source).digest("hex");
}

function replaceOne(source, before, after) {
  if (source.split(before).length !== 2) throw new Error("Expected one " + before.slice(0, 100));
  return source.replace(before, after);
}

async function write(path, source) {
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, source, { flag: "wx" });
}

const treeSource = replaceOne(await readFile(".cache/treehot/tree/" + tree, "utf8"),
  "      const currentSelectedIds = selectionStoreRef.current.getSelectedIds();\n      const merge = interactionMergeFromModifiers(event);",
  "      const merge = interactionMergeFromModifiers(event);\n      if (item.onSelectionIntent?.(merge === \"range\")) return;\n      const currentSelectedIds = selectionStoreRef.current.getSelectedIds();");
const dataSource = replaceOne(inputs.get(data), "  onClick?: (event: React.MouseEvent, context: TreeDataActivationContext) => void;",
  "  /** 🕹️ Lets an actor-owned selection gesture claim the event before the local selection changes. */\r\n  onSelectionIntent?: (extend: boolean) => boolean;\r\n  onClick?: (event: React.MouseEvent, context: TreeDataActivationContext) => void;");
const contextSource = replaceOne(inputs.get(context), "  readonly onIntent: (intent: UiIntent, windowId?: string) => void | Promise<void | InputOutcomeV1>;",
  "  readonly onIntent: (intent: UiIntent, windowId?: string) => void | Promise<void | InputOutcomeV1>;\n  readonly onTreeSelectionIntent?: (location: Readonly<{ surface: string; bodyKey: string; treeKey: string }>, authoredPath: string, extend: boolean) => boolean;");
let nodeSource = inputs.get(nodeTree);
for (const [before, after] of [
  ["rowAdmission?: RowActionAdmissionControllerV1, blockContent = false): TreeDataItem", "rowAdmission?: RowActionAdmissionControllerV1, blockContent = false, rangeGesture?: (authoredPath: string, extend: boolean) => boolean, parentAuthoredPath?: string): TreeDataItem"],
  ["  const domId = uiNodeDomId(state.surface, windowPath ?? record.key, record.id);", "  const authoredPath = rangeGesture ? treeWindowPathOf(parentAuthoredPath, record.key) : undefined;\n  const domId = uiNodeDomId(state.surface, windowPath ?? record.key, record.id);"],
  ["walk, windowPath ?? parentWindowPath, rowAdmission, blockContent))", "walk, windowPath ?? parentWindowPath, rowAdmission, blockContent, rangeGesture, authoredPath))"],
  ["    onClick: record.disabled ? undefined : activateBinding", "    onSelectionIntent: !record.disabled && pickClick && rangeGesture && authoredPath ? (extend) => rangeGesture(authoredPath, extend) : undefined,\n    onClick: record.disabled ? undefined : activateBinding"],
  ["    const sectionRecords = detached", "    const selectionIntent = context.onTreeSelectionIntent;\n    const location = windows && !detached && rootActivate ? { surface: state.surface, bodyKey: windows.bodyKey, treeKey: record.key } : undefined;\n    const rangeGesture = selectionIntent && location ? (path: string, extend: boolean) => selectionIntent(location, path, extend) : undefined;\n    const sectionRecords = detached"],
  ["walk, windowPath, rowAdmission, detached))", "walk, windowPath, rowAdmission, detached, rangeGesture, rangeGesture ? treeWindowPathOf(context.windowPath, sectionRecord.key) : undefined))"],
]) nodeSource = replaceOne(nodeSource, before, after);

const gestureSource = "import { createTreeRangeCommitGate, type TreeRangeCommit, type TreeRangeExpansion, type TreeRangePrepare, type TreeRangeReady, type TreeRangeScope } from \"../🟦️.ts\";\n\ntype TreeRangeIdentity = Pick<TreeRangeScope, \"activation\" | \"bodyKey\" | \"treeKey\">;\ntype TreeRangeCapture = Readonly<{ scope: TreeRangeScope; expansion: TreeRangeExpansion }>;\n\nexport interface TreeRangeGestureHost {\n  identity(): TreeRangeIdentity | undefined;\n  capture(): TreeRangeCapture | undefined;\n  scope(): TreeRangeScope | undefined;\n  prepare(request: TreeRangePrepare, signal: AbortSignal): Promise<TreeRangeReady | undefined>;\n  commit(request: TreeRangeCommit): void;\n  fail(error: unknown): void;\n}\n\nfunction sameIdentity(left: TreeRangeIdentity, right: TreeRangeIdentity): boolean {\n  return left.activation === right.activation && left.bodyKey === right.bodyKey && left.treeKey === right.treeKey;\n}\n\n/** 🕹️ Keeps the authored anchor through window refreshes for one admitted tree route. */\nexport function createTreeRangeGesture(host: TreeRangeGestureHost) {\n  const gate = createTreeRangeCommitGate();\n  let anchor: { identity: TreeRangeIdentity; path: string } | undefined;\n  let active: AbortController | undefined;\n\n  function cancel(): void {\n    gate.invalidate();\n    const previous = active;\n    active = undefined;\n    previous?.abort();\n  }\n\n  async function prepare(request: TreeRangePrepare, controller: AbortController): Promise<void> {\n    try {\n      const result = await host.prepare(request, controller.signal);\n      if (active !== controller) return;\n      const scope = result ? host.scope() : undefined;\n      const commit = result && scope ? gate.ready(result, scope) : undefined;\n      if (commit) host.commit(commit);\n    } catch (error) {\n      if (active === controller) host.fail(error);\n    } finally {\n      if (active === controller) {\n        active = undefined;\n        gate.invalidate();\n      }\n    }\n  }\n\n  return {\n    select(path: string, extend: boolean): boolean {\n      cancel();\n      const identity = host.identity();\n      if (!identity) anchor = undefined;\n      if (!extend) {\n        anchor = identity ? { identity: { ...identity }, path } : undefined;\n        return false;\n      }\n      if (!identity) return true;\n      const captured = host.capture();\n      if (!captured || !sameIdentity(captured.scope, identity)) return true;\n      const start = anchor && sameIdentity(anchor.identity, identity) ? anchor.path : path;\n      const request = gate.prepare(captured.scope, start, path, captured.expansion);\n      const controller = new AbortController();\n      active = controller;\n      void prepare(request, controller);\n      return true;\n    },\n\n    dispose(): void {\n      anchor = undefined;\n      cancel();\n    },\n  };\n}\n";
for (const [path, source] of [[tree, treeSource], [data, dataSource], [context, contextSource], [nodeTree, nodeSource], [gesture, gestureSource]]) {
  if (path !== gesture && await readFile(path, "utf8") !== inputs.get(path)) throw new Error("Concurrent change to " + path);
  await write(stageTree + path, source);
}
const bases = Object.fromEntries([...inputs].map(([path, source]) => [path, sha(source)]));
await write(stage + "/stage.json", JSON.stringify({ version: 1, id: "draw-tree-range-gesture", lane: "agent", title: "Draw Tree Range Gesture", bases: { ...bases, [gesture]: null }, deletes: [] }, null, 2) + "\n");
console.log(JSON.stringify({ stage, gesture, tree, data, nodeTree, context }));
