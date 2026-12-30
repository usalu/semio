/** 🧭️ Hash-guarded additive camera-key overlay; apply only while the release owner holds its source lock. */
import { createHash } from "node:crypto";
import { homedir } from "node:os";
import { readFile, rename, stat, unlink, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const workspace = resolve(import.meta.dir, "../../../../../../.."), pinned = join(homedir(), ".rb", "pg");
const world = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost";
export const hostPath = join(pinned, world, "🟦️.tsx"), keyboardPath = join(pinned, world, "⌨️keyboard", "🟦️.ts");
const generated = join(import.meta.dir, "🗑️generated");
const liveKeyboardPath = join(workspace, world, "⌨️keyboard", "🟦️.ts");
const original = { host: "57bd8ceff089d05ab91cbd68754513de3e31fa96d9a709c806dd03c264735eef", keyboard: "e4a0baf97a634b6eb7e249e1041a77c7552ab62b8e292911452ffd8d52f5cd37", live: "6dda325608e6fc8977de87347855c9c2d40ef49d975a5359e0c8f06af5f09303" };
const applied = { host: "dbbdd4edda33a241f9085c8a4014953657427b9e65393d003c3fb0e5e7a8cc4a", keyboard: "eb659176ad849bb96181ff7892ecb058d407c0b623a3d43d4debeeae2b69df3f" };
const parseTargets = (host: string, keyboard: string) => {
  new Bun.Transpiler({ loader: "tsx" }).transformSync(host);
  new Bun.Transpiler({ loader: "ts" }).transformSync(keyboard);
};
const hash = (value: string) => createHash("sha256").update(value).digest("hex");
const replaceOnce = (source: string, before: string, after: string) => {
  if (source.split(before).length !== 2) throw Error(`overlay anchor changed: ${before.slice(0, 100)}`);
  return source.replace(before, after);
};

export async function planWorldCameraOverlay() {
  const devices = await Promise.all([generated, dirname(hostPath), dirname(keyboardPath)].map(async path => (await stat(path)).dev));
  if (!devices.every(device => device === devices[0])) throw Error("ticket staging and pinned targets are not on the same filesystem");
  const [host, keyboard, live] = await Promise.all([readFile(hostPath, "utf8"), readFile(keyboardPath, "utf8"), readFile(liveKeyboardPath, "utf8")]);
  if (hash(live) !== original.live) throw Error("live camera helper source changed");
  const before = { host: hash(host), keyboard: hash(keyboard) };
  if (before.host === applied.host && before.keyboard === applied.keyboard) { parseTargets(host, keyboard); return { status: "already-applied" as const, host, keyboard, before, after: before }; }
  if (before.host !== original.host || before.keyboard !== original.keyboard) throw Error("pinned World3d source differs from the exact reviewed pair");
  const start = live.indexOf("/** 🔗️ Whether the editor binds the pressed chord");
  const end = live.indexOf("/** ⏱️ A run of arrow keys", start);
  if (start < 0 || end < 0) throw Error("live camera helper anchors changed");
  const imports = 'import { keybindingControlIdV1 } from "../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";\nimport { keyboardEventMatchesChord, type KeyboardEventLike } from "../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";\nimport type { AppArgumentKeybindingV1 } from "../../🗣️Interpreter/🖱️surface-menu/🟦️.ts";\n';
  const chooser = `\n/** 🧭️ Yields a focused camera key only when no editor binding owns it. */\nexport function worldCameraKeyV1(event: KeyboardEventLike & { readonly defaultPrevented?: boolean; readonly isComposing?: boolean }, onSurface: boolean, camera: WorldKeyboardCameraV1, bindings: readonly AppArgumentKeybindingV1[], overrides: ReadonlyMap<string, string>) {\n  if (!onSurface || event.ctrlKey || event.metaKey || event.altKey || event.defaultPrevented || event.isComposing || editorBindsKeyV1(event, bindings, overrides)) return null;\n  return worldKeyboardCameraV1(camera, event.key, event.shiftKey);\n}\n`;
  const nextKeyboard = imports + keyboard + "\n" + live.slice(start, end) + chooser;
  let nextHost = replaceOnce(host, 'useMemo, useRef, useState } from "../⚛️react-port/🟦️.ts";', 'useMemo, useRef, useState, useContext } from "../⚛️react-port/🟦️.ts";');
  nextHost = replaceOnce(nextHost, 'useLabel, windowChromeClearedTopOffset } from "@semio-tech/ui-react";', 'useLabel, useUiKeybindingsByControlId, windowChromeClearedTopOffset } from "@semio-tech/ui-react";');
  nextHost = replaceOnce(nextHost, 'import { openSurfaceContextMenu } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";', 'import { AppArgumentKeybindingsContext, openSurfaceContextMenu } from "../🗣️Interpreter/🖱️surface-menu/🟦️.ts";\nimport { worldCameraKeyV1, type WorldKeyboardCameraV1 } from "./⌨️keyboard/🟦️.ts";');
  nextHost = replaceOnce(nextHost, '  const viewportLabel = useLabel(shellScope ? "ui.host.viewport3d" : undefined);', '  const { noteUserMovedCamera, dispatchWorldCameraDebounced } = core;\n  const cameraBindings = useContext(AppArgumentKeybindingsContext);\n  const cameraOverrides = useUiKeybindingsByControlId();\n  const viewportLabel = useLabel(shellScope ? "ui.host.viewport3d" : undefined);');
  nextHost = replaceOnce(nextHost, 'aria-keyshortcuts="ContextMenu Shift+F10"', 'aria-keyshortcuts="ContextMenu Shift+F10 ArrowLeft ArrowRight ArrowUp ArrowDown Shift+ArrowLeft Shift+ArrowRight Shift+ArrowUp Shift+ArrowDown + -"');
  nextHost = replaceOnce(nextHost, '      onKeyDown={(event) => {\n        if (!world3dSuggestionsKeyChord(event.nativeEvent)) return;', '      onKeyDown={(event) => {\n        const moved = worldCameraKeyV1(event.nativeEvent, event.target === event.currentTarget, cameraState as WorldKeyboardCameraV1, cameraBindings, cameraOverrides);\n        if (moved) {\n          event.preventDefault();\n          event.stopPropagation();\n          const next = { ...cameraState, ...moved };\n          noteUserMovedCamera();\n          adoptViewportCamera(next, true);\n          dispatchWorldCameraDebounced(next);\n          return;\n        }\n        if (!world3dSuggestionsKeyChord(event.nativeEvent)) return;');
  parseTargets(nextHost, nextKeyboard);
  const after = { host: hash(nextHost), keyboard: hash(nextKeyboard) };
  if (after.host !== applied.host || after.keyboard !== applied.keyboard) throw Error("reviewed output digest changed");

  return { status: "ready" as const, host: nextHost, keyboard: nextKeyboard, before, after };
}

if (import.meta.main) {
  const mode = process.argv[2] ?? "--check";
  if (mode !== "--check" && mode !== "--apply") throw Error("use --check or --apply under the release lock");
  const plan = await planWorldCameraOverlay();
  if (mode === "--apply" && plan.status === "ready") {
    if (plan.after.host !== applied.host || plan.after.keyboard !== applied.keyboard) throw Error("reviewed output digest changed");
    const files = [[hostPath, plan.host, plan.before.host], [keyboardPath, plan.keyboard, plan.before.keyboard]] as const;
    const stages: string[] = [], originals = await Promise.all(files.map(([path]) => readFile(path, "utf8")));
    let committed = 0;
    try {
      for (let i = 0; i < files.length; i++) { const stage = join(generated, `world-camera-overlay-${i}.tmp`); await writeFile(stage, files[i]![1], { flag: "wx" }); stages.push(stage); }
      for (const [path,, expected] of files) if (hash(await readFile(path, "utf8")) !== expected) throw Error("pinned source changed before application");
      for (let i = 0; i < files.length; i++) { await rename(stages[i]!, files[i]![0]); committed++; }
    } catch (error) {
      for (let i = committed - 1; i >= 0; i--) {
        const [path, content] = files[i]!;
        if (hash(await readFile(path, "utf8")) !== hash(content)) throw new AggregateError([error], "overlay rollback refused: source changed after write");
        const rollback = join(generated, `world-camera-overlay-${i}.rollback.tmp`);
        await writeFile(rollback, originals[i]!, { flag: "wx" });
        try { await rename(rollback, path); } finally { await unlink(rollback).catch(() => {}); }
      }
      throw error;
    } finally { for (const stage of stages) await unlink(stage).catch(() => {}); }
  }
  console.log(JSON.stringify({ mode, status: plan.status, before: plan.before, after: plan.after, hostPath, keyboardPath }, null, 2));
}
