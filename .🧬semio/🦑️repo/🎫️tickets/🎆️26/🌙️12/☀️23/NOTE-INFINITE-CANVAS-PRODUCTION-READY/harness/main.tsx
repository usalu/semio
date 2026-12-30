import "./styles.css";
import { createElement, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { UIFind, UIFindProvider } from "@repo/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔎️ShellSearch/🟦️.tsx";
import { createRoot } from "react-dom/client";
import { InkCanvasHost } from "@repo/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🟦️.tsx";
import { initUiLocaleSync } from "@repo/🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts";
import surface from "@repo/🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🧩️ink-canvas-surface/🔣️.json";
import preview from "@repo/🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🧩️ink-preview/🔣️.json";
import { kanbanPreview } from "./kanban.ts";
import { apply, documentString, interactionId, type Scene } from "./stand-in.ts";

const query = new URLSearchParams(location.search);
initUiLocaleSync((query.get("lang") ?? "en") as any);
document.documentElement.lang = query.get("lang") ?? "en";
document.documentElement.classList.toggle("dark", matchMedia("(prefers-color-scheme: dark)").matches);

const base = { visible: true, locked: false };
const item = (id: string, x: number, y: number, width: number, height: number, rest: object) => ({ id, interactionId: interactionId(id), name: id, x, y, width, height, ...base, ...rest });
const text = (id: string, x: number, y: number, words: string) => item(id, x, y, 160, 60, { kind: "text", paragraphs: [{ runs: [{ text: words }] }], fontSize: 16, fontWeight: "normal", align: "left" });
const stroke = (id: string, x: number, y: number) => item(id, x, y, 120, 60, { kind: "stroke", points: Array.from({ length: 24 }, (_, i) => [i * 5, 30 + 25 * Math.sin(i / 3)]), strokeWidth: 3, color: [0.2, 0.4, 0.8, 1] });
const table = (id: string, x: number, y: number) => item(id, x, y, 220, 100, { kind: "table", columns: ["Room", "Area"], rows: [[{ content: "Kitchen with a long description that wraps over several lines" }, { content: "12" }], [{ content: "Bath" }, { content: "6" }]] });
const math = (id: string, x: number, y: number) => item(id, x, y, 140, 50, { kind: "math", tex: "a^2+b^2=c^2", displayMode: true });
const resize = (node: any): any => ({ ...node, ...(node.direction === "row" && node.region?.startsWith("card") ? { height: 36, padding: 6, stroke: { token: "border" } } : {}), ...(node.region?.startsWith("column:") ? { grow: 1, padding: 8, gap: 6, fill: { token: "muted" } } : {}), ...(node.region?.startsWith("card:") ? { children: [{ key: `t:${node.region}`, type: "text", size: 12, paragraphs: [{ runs: [{ text: node.label }] }] }] } : node.children ? { children: node.children.map(resize) } : {}) });
const kanban = item("kanban", 40, 260, 420, 220, { kind: "widget", widget: "note.kanban", state: "{}", preview: { ...resize(preview.kanban.tree), gap: 8 } });

function demo() {
  const blocks: any[] = [text("title", 40, 40, "Drag me"), text("second", 240, 40, "Second note"), table("table", 440, 40), math("math", 700, 60), stroke("stroke", 40, 140), kanban, ...surface.document.blocks.filter((block: any) => block.id === "card").map((block: any) => ({ ...block, x: 500, y: 260, interactionId: interactionId("card") }))];
  if (query.has("board")) blocks.splice(0, blocks.length, item("board", 40, 40, 560, 320, { kind: "widget", widget: "note.kanban", state: "{}", preview: kanbanPreview }));
  if (query.has("link")) blocks.push(item("link", 0, 0, 1, 1, { kind: "widget", widget: "note.connector", state: JSON.stringify({ from: { anchor: "auto", blockId: "title" }, to: { anchor: "auto", blockId: "math" }, routing: "curve", startCap: "none", endCap: "arrow", stroke: "default", strokeWidth: 2, dash: "solid", label: "" }), preview: { key: "l", type: "link", from: { blockId: "title", anchor: "auto" }, to: { blockId: "math", anchor: "auto" }, routing: "curve", endCap: "arrow", stroke: { token: "foreground" }, strokeWidth: 2 } }));
  const locked = query.get("locked");
  return blocks.map((block) => (block.id === locked ? { ...block, locked: true } : block));
}

function many(count: number) {
  const columns = Math.ceil(Math.sqrt(count * 1.6));
  return Array.from({ length: count }, (_, i) => {
    const x = (i % columns) * 260;
    const y = Math.floor(i / columns) * 160;
    const id = `b${i}`;
    if (i % 25 === 0) return { ...kanban, id, interactionId: interactionId(id), x, y, width: 240, height: 140 };
    if (i % 5 === 1) return stroke(id, x, y);
    if (i % 10 === 2) return table(id, x, y);
    if (i % 10 === 3) return math(id, x, y);
    if (i % 5 === 4) return { ...surface.document.blocks[0], id, interactionId: interactionId(id), x, y, width: 230, height: 140 };
    return text(id, x, y, `Note ${i}`);
  });
}

const count = Number(query.get("n") ?? 0);
const german = query.get("lang") === "de";
const insertables = [
  ["text", "Text", "Text", "text", "basic"],
  ["image", "Image", "Bild", "image", "basic"],
  ["table", "Table", "Tabelle", "table", "basic"],
  ["math", "Formula", "Formel", "sigma", "basic"],
  ["note.sticky", "Sticky note", "Haftnotiz", "sticky-note", "board"],
  ["note.shape", "Shape", "Form", "shapes", "board"],
  ["note.connector", "Connector", "Verbinder", "spline", "board"],
  ["note.frame", "Frame", "Rahmen", "frame", "board"],
  ["note.checklist", "Checklist", "Checkliste", "list-checks", "planning"],
  ["note.kanban", "Kanban board", "Kanban-Tafel", "square-kanban", "planning"],
  ["note.poll", "Poll", "Umfrage", "vote", "planning"],
  ["note.timer", "Timer", "Timer", "timer", "planning"],
  ["note.code", "Code", "Code", "code", "media"],
  ["note.chart", "Chart", "Diagramm", "chart-column", "media"],
  ["note.bookmark", "Bookmark", "Lesezeichen", "bookmark", "media"],
  ["note.file", "File", "Datei", "paperclip", "media"],
  ["note.media", "Audio or video", "Audio oder Video", "clapperboard", "media"],
].map(([id, en, de, icon, category]) => ({ id, label: german ? de : en, icon, category, categoryLabel: { basic: german ? "Grundlagen" : "Basics", board: german ? "Tafel" : "Board", planning: german ? "Planung" : "Planning", media: german ? "Medien" : "Media" }[category!] }));
const initial: Scene = { doc: { schema: "ink.document", id: "stand-in", camera: { x: 0, y: 0, zoom: 1 }, gridVisible: true, title: "Stand-in note", findItems: (count ? many(count) : demo()).map((block: any) => ({ id: block.id, label: block.paragraphs?.[0]?.runs[0]?.text || block.name, category: block.kind })), insertables: query.has("plain") ? undefined : insertables, blocks: count ? many(count) : demo() }, selection: count ? Array.from({ length: Math.min(200, count) }, (_, i) => `b${i}`).filter(() => query.has("selected")) : [] };
const utilities = ["selectDirect", "selectMarquee", "pan", "pencil", "eraserStroke", "eraserPoint", "text", "table", "image", "note.sticky", "note.connector"];
const log: unknown[] = [];
(window as any).standIn = { log };

function App() {
  const [scene, setScene] = useState(initial);
  const [utility, setUtility] = useState("selectDirect");
  const open = useRef<{ before: any }>({ before: null });
  const onAction = useCallback((event: any) => {
    if (event.action !== "interactionHover") log.push(event);
    if (event.action === "setActiveUtility") return setUtility(event.args.utilityId);
    setScene((previous) => apply(previous, event.action, event.args, open.current));
  }, []);
  (window as any).standIn.scene = scene;
  const documentJson = useMemo(() => documentString(scene.doc), [scene.doc]);
  const selectionJson = useMemo(() => JSON.stringify(scene.selection), [scene.selection]);
  const node = (surfaceId: string, viewMode: string) => ({ type: "componentScene", surfaceId, controllerId: "stand-in", componentKind: "ink-canvas", inkCanvas: { documentJson, selectionJson, activeUtility: utility, viewMode, interactive: viewMode !== "navigator", interactionDomain: { id: "blocks", granularityId: "block" } } });
  return (
    <div className="flex h-full flex-col">
      <div className="flex flex-wrap gap-1 p-1 text-xs">
        {utilities.map((entry) => (
          <button key={entry} type="button" aria-pressed={utility === entry} className="border px-1 aria-pressed:bg-muted" onClick={() => setUtility(entry)}>
            {entry}
          </button>
        ))}
      </div>
      <div className="relative min-h-0 flex-1">{createElement(InkCanvasHost, { node: node("main", "composite") as any, onAction })}</div>
      {count ? null : <div className="absolute right-2 bottom-2 z-40 h-32 w-48 border">{createElement(InkCanvasHost, { node: node("mini", "navigator") as any, onAction })}</div>}
    </div>
  );
}

function Find() {
  const [open, setOpen] = useState(false);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "f" || !(event.metaKey || event.ctrlKey)) return;
      event.preventDefault();
      setOpen(true);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  return <UIFind open={open} onOpenChange={setOpen} />;
}

createRoot(document.getElementById("root")!).render(
  <UIFindProvider>
    <App />
    <Find />
  </UIFindProvider>,
);
