/** 🚀️ Proof of concept of the raster plugin as a static, local-only image editor. */
import { $, PAINT, announce, canvas, doc, state, view, size } from "./state.ts";
import { draw, fit, flattened, frames, zoomAt } from "./render.ts";
import { TOOLS, build, fitIfNeeded, redo, refresh, setColor, setTool, swapColors, undo, updateOptions } from "./panels.ts";
import { attach, keyboard } from "./input.ts";
import { busy } from "./tasks.ts";
import { applyTransform, dropSession, free } from "./transform.ts";
import { copy, cropTo, cut, deselect, fillWith, invertSelection, layerCommands, removeSelection, selectAll } from "./commands.ts";
import { current, encodeBlob, exportBlob, exportDialog, forget, newDocument, openDialog, openImage, pasteImage, restoreSession, saveProject, schedule, unsaved } from "./files.ts";
import { EXTENSION } from "./project.ts";
import { list } from "./persist.ts";

doc.onChange = () => {
  dropSession();
  if (!doc.layers[doc.active]?.mask) state.target = "pixels";
  schedule();
  refresh();
  if (state.tool === "transform") updateOptions();
  fitIfNeeded();
};

$<HTMLInputElement>("fg").oninput = event => setColor((event.target as HTMLInputElement).value);
$<HTMLInputElement>("bg").oninput = event => setColor((event.target as HTMLInputElement).value, true);
$("swap").onclick = swapColors;
$<HTMLInputElement>("file").onchange = event => {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (file) void openImage(file, file.name);
  input.value = "";
};
addEventListener("dragover", event => event.preventDefault());
addEventListener("drop", event => {
  event.preventDefault();
  const file = [...(event.dataTransfer?.files ?? [])].find(f => f.type.startsWith("image/") || f.name.endsWith(EXTENSION));
  if (file) void openImage(file, file.name, doc.cursor > 0 && !file.name.endsWith(EXTENSION));
});
const typing = (event: Event) => (event.target as HTMLElement).closest?.("input:not([type=range]):not([type=checkbox]):not([type=color]), textarea, select, dialog");
addEventListener("paste", event => {
  if (typing(event)) return;
  event.preventDefault();
  void pasteImage([...(event.clipboardData?.files ?? [])].find(f => f.type.startsWith("image/")));
});
addEventListener("copy", event => !typing(event) && (event.preventDefault(), void copy()));
addEventListener("cut", event => !typing(event) && (event.preventDefault(), void cut()));
addEventListener("keydown", event => {
  if (typing(event) || busy) return;
  const key = event.key.toLowerCase();
  const command = event.ctrlKey || event.metaKey;
  const run = (action: () => unknown) => (event.preventDefault(), action());
  if (command) {
    if (key === "z") run(event.shiftKey ? redo : undo);
    else if (key === "y") run(redo);
    else if (key === "o") run(openDialog);
    else if (key === "e") run(exportDialog);
    else if (key === "s") run(saveProject);
    else if (key === "a") run(selectAll);
    else if (key === "d") run(deselect);
    else if (key === "i" && event.shiftKey) run(invertSelection);
    else if (key === "j") run(layerCommands.duplicate);
    else if (key === "0") run(fit);
    else if (key === "1") run(() => zoomAt(1 / view.zoom));
    return;
  }
  if (key === " ") return void ((event.target as HTMLElement).tagName !== "BUTTON" && run(() => (keyboard.space = true)));
  const tool = TOOLS.find(([, shortcut]) => shortcut.toLowerCase() === key);
  if (tool) run(() => (setTool(tool[0]), announce(document.getElementById(`tool-${tool[0]}`)!.getAttribute("aria-label")!)));
  else if (key === "delete" || key === "backspace") run(() => (event.altKey ? fillWith(state.fg) : removeSelection()));
  else if (key === "x") run(swapColors);
  else if (key === "d") run(() => (setColor("#000000"), setColor("#ffffff", true)));
  else if (key === "[" || key === "]") run(() => ((state.size = Math.max(1, Math.min(500, Math.round(state.size * (key === "]" ? 1.25 : 0.8)) + (key === "]" ? 1 : 0)))), PAINT.includes(state.tool) && updateOptions(), draw(false)));
  else if (key === "+" || key === "=") run(() => zoomAt(1.25));
  else if (key === "-") run(() => zoomAt(0.8));
  else if (key === "escape") run(() => (free ? setTool("move") : keyboard.crop ? ((keyboard.crop = null), updateOptions(), draw()) : deselect()));
  else if (key === "enter" && keyboard.crop) run(() => (cropTo(keyboard.crop!), (keyboard.crop = null), updateOptions()));
  else if (key === "enter" && free) run(applyTransform);
});
addEventListener("keyup", event => event.key === " " && (keyboard.space = false));
addEventListener("beforeunload", event => unsaved() && event.preventDefault());
new ResizeObserver(() => draw()).observe(canvas);

attach();
setColor(state.fg);
newDocument(1280, 800, "#ffffff");
build();
fit();
Object.assign(window, { poc: { doc, view, frames, size, forget, list, busy: () => busy, saved: () => !unsaved(), documentId: () => current.id, exportBlob, encode: encodeBlob, composite: () => flattened().getContext("2d")!.getImageData(0, 0, doc.width, doc.height).data } });
void restoreSession();
