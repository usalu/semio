/** 🎭️ Stand-in for the note plugin: applies canvas events to a scene only as far as trying the canvas needs. */
type Item = any;
export const interactionId = (id: string) => `note-play-block:${id}`;
export type Scene = { doc: any; selection: string[] };

const walk = (items: Item[], id: string): { list: Item[]; index: number } | null => {
  for (let index = 0; index < items.length; index++) {
    if (items[index].id === id) return { list: items, index };
    const inner = items[index].children ? walk(items[index].children, id) : null;
    if (inner) return inner;
  }
  return null;
};
const copy = (items: Item[]): Item[] => items.map((item) => (item.children ? { ...item, children: copy(item.children) } : item));
const edit = (doc: any, change: (blocks: Item[]) => void) => {
  const blocks = copy(doc.blocks);
  change(blocks);
  return { ...doc, blocks };
};
const shift = (item: Item, dx: number, dy: number): Item => ({ ...item, x: item.x + dx, y: item.y + dy, ...(item.children ? { children: item.children.map((child: Item) => shift(child, dx, dy)) } : {}) });

const findNode = (node: any, region: string, parent: any = null): { node: any; parent: any } | null => {
  if (node.region === region) return { node, parent };
  for (const child of node.children ?? []) {
    const found = findNode(child, region, node);
    if (found) return found;
  }
  return null;
};

function widgetInput(block: Item, region: string, input: any): Item {
  const preview = structuredClone(block.preview);
  const found = findNode(preview, region);
  if (!found) return block;
  if (input.type === "toggle") found.node.checked = input.checked;
  if (input.type === "commitText") found.node.value = input.value;
  if (input.type === "move") {
    const target = findNode(preview, input.toRegion);
    if (!target) return block;
    found.parent.children.splice(found.parent.children.indexOf(found.node), 1);
    const items = target.node.children.filter((child: any) => child.region);
    const before = items[input.index];
    target.node.children.splice(before ? target.node.children.indexOf(before) : target.node.children.length, 0, found.node);
  }
  return { ...block, preview };
}

let serial = 0;

function applyOne(doc: any, event: any): any {
  if (event.operation === "putAsset") return { ...doc, assets: { ...doc.assets, [event.key]: event.asset } };
  let assets = doc.assets;
  const next = edit(doc, (blocks) => {
    if (event.operation === "addBlock") blocks.push({ ...event.block, interactionId: interactionId(event.block.id) });
    const at = event.blockId ? walk(blocks, event.blockId) : null;
    if (event.operation === "updateBlock" && at) at.list[at.index] = { ...event.block, interactionId: interactionId(event.blockId), preview: event.block.preview ?? at.list[at.index].preview };
    if (event.operation === "removeBlock" && at) at.list.splice(at.index, 1);
    if (event.operation === "widgetInput" && at) at.list[at.index] = widgetInput(at.list[at.index], event.region, event.input);
    if (event.operation === "reorderBlocks") {
      const moved = blocks.filter((block) => event.blockIds.includes(block.id));
      const rest = blocks.filter((block) => !event.blockIds.includes(block.id));
      const first = blocks.findIndex((block) => event.blockIds.includes(block.id));
      const position = event.to === "front" ? rest.length : event.to === "back" ? 0 : Math.max(0, Math.min(rest.length, first + (event.to === "forward" ? 1 : -1)));
      blocks.splice(0, blocks.length, ...rest.slice(0, position), ...moved, ...rest.slice(position));
    }
    if (event.operation === "groupBlocks") {
      const members = blocks.filter((block) => event.blockIds.includes(block.id));
      const x = Math.min(...members.map((block) => block.x));
      const y = Math.min(...members.map((block) => block.y));
      const id = `group-${++serial}`;
      const group = { id, interactionId: interactionId(id), name: "Group", kind: "group", x, y, width: Math.max(...members.map((block) => block.x + block.width)) - x, height: Math.max(...members.map((block) => block.y + block.height)) - y, visible: true, locked: false, children: members };
      blocks.splice(0, blocks.length, ...blocks.filter((block) => !event.blockIds.includes(block.id)), group);
    }
    if (event.operation === "ungroupBlock" && at) at.list.splice(at.index, 1, ...at.list[at.index].children);
    if (event.operation === "addWidget") {
      const id = `added-${++serial}`;
      const common = { id, interactionId: interactionId(id), name: event.widget, x: event.x, y: event.y, width: event.width ?? 220, height: event.height ?? 120, visible: true, locked: false };
      if (event.widget === "text") blocks.push({ ...common, kind: "text", paragraphs: [{ runs: [{ text: "" }] }], fontSize: 18, fontWeight: "normal", align: "left" });
      else if (event.widget === "table") blocks.push({ ...common, kind: "table", columns: ["A", "B"], rows: [[{ content: "" }, { content: "" }]] });
      else if (event.widget === "math") blocks.push({ ...common, kind: "math", tex: "E = mc^2", displayMode: true });
      else blocks.push({ ...common, kind: "widget", widget: event.widget, state: "{}", preview: { key: "root", type: "box", direction: "column", padding: 8, fill: { token: "muted" }, children: [{ key: "t", type: "text", size: 14, paragraphs: [{ runs: [{ text: event.widget }] }] }] } });
    }
    if (event.operation === "importContent")
      event.items.forEach((item: any, index: number) => {
        const id = `import-${++serial}`;
        const common = { id, interactionId: interactionId(id), name: item.name ?? item.mime, x: event.x + index * 16, y: event.y + index * 16, width: 220, height: 120, visible: true, locked: false };
        if (item.dataUrl) {
          assets = { ...assets, [id]: { mime: item.mime, data: item.dataUrl } };
          blocks.push({ ...common, kind: "image", imageKey: id });
        } else blocks.push({ ...common, kind: "text", paragraphs: String(item.text).split("\n").map((text) => ({ runs: [{ text }] })), fontSize: 16, fontWeight: "normal", align: "left" });
      });
  });
  return { ...next, assets };
}

export function apply(scene: Scene, action: string, args: any, open: { before: any | null }): Scene {
  if (action === "renameNote") return { ...scene, doc: { ...scene.doc, title: args.value } };
  if (action === "setPencilWidth") return { ...scene, doc: { ...scene.doc, pencilWidth: args.value } };
  if (action === "setPencilColor" || action === "setPencilOpacity") {
    const [r, g, b, a] = scene.doc.pencilColor ?? [0, 0, 0, 1];
    if (action === "setPencilOpacity") return { ...scene, doc: { ...scene.doc, pencilColor: [r, g, b, args.value] } };
    const hex = String(args.value);
    return { ...scene, doc: { ...scene.doc, pencilColor: hex ? [...[1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16) / 255), a] : undefined } };
  }
  if (action === "revealBlock") {
    const block = walk(scene.doc.blocks, args.blockId);
    if (!block) return scene;
    const { x, y } = block.list[block.index];
    const zoom = scene.doc.camera.zoom;
    return { ...scene, doc: { ...scene.doc, camera: { x: 96 - x * zoom, y: 96 - y * zoom, zoom } } };
  }
  if (action === "setCamera") return { ...scene, doc: { ...scene.doc, camera: args.camera } };
  if (action === "interactionSelect") {
    const ids: string[] = JSON.parse(args.targets).map((target: any) => target.id.replace(interactionId(""), ""));
    const held = new Set(scene.selection);
    const selection = args.merge === "additive" ? [...new Set([...scene.selection, ...ids])] : args.merge === "invertive" ? [...scene.selection.filter((id) => !ids.includes(id)), ...ids.filter((id) => !held.has(id))] : ids;
    return { ...scene, selection };
  }
  if (action !== "inkApplyEvents") return scene;
  if (args.phase === "abort") {
    const doc = open.before ?? scene.doc;
    open.before = null;
    return { ...scene, doc };
  }
  const gesture = args.gestureJson ? JSON.parse(args.gestureJson) : null;
  if (args.phase === "stream") open.before ??= scene.doc;
  if (args.phase !== "stream") open.before = null;
  let doc = scene.doc;
  for (const event of JSON.parse(args.eventsJson)) doc = applyOne(doc, event);
  if (gesture && args.phase !== "stream") doc = edit(doc, (blocks) => gesture.ids.forEach((id: string) => {
    const at = walk(blocks, id);
    if (at) at.list[at.index] = shift(at.list[at.index], gesture.dx, gesture.dy);
  }));
  return { ...scene, doc };
}

const written = new WeakMap<object, string>();
/** 🧾️ The scene's document string; unchanged blocks are written once, as the guest worker's cost is not the host's. */
export function documentString(doc: any): string {
  const { blocks, ...rest } = doc;
  const parts = blocks.map((block: any) => {
    let value = written.get(block);
    if (value === undefined) written.set(block, (value = JSON.stringify(block)));
    return value;
  });
  return `${JSON.stringify(rest).slice(0, -1)},"blocks":[${parts.join(",")}]}`;
}
