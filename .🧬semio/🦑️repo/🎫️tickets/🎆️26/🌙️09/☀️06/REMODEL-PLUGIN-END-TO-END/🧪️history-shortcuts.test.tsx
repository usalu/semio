import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { HistoryBodyScopeContext, HistoryShortcutSettingsContext, historyActionVerbV1, useHistoryShortcutV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🌳️tree-windows/history-shortcuts.ts";
const record = (scope: string, name: string, version = 1, trigger = "activate") => ({ bindings: [{ trigger, action: {scope, name, version} }] }) as any;
function Result({node}: {node: any}) { const text = useHistoryShortcutV1(node); return <span data-value={text === undefined ? "inherit" : text === null ? "unbound" : text} />; }
function draw(node: any, inside: boolean, overrides: Record<string,string> = {}) { return renderToStaticMarkup(<HistoryShortcutSettingsContext.Provider value={{controllerId:"editor", overrides}}><HistoryBodyScopeContext.Provider value={inside}><Result node={node}/></HistoryBodyScopeContext.Provider></HistoryShortcutSettingsContext.Provider>); }
describe("history shortcut ownership", () => {
 it("requires the exact controller, activation and version", () => { expect(historyActionVerbV1(record("editor","undo"), "editor")).toBe("undo"); expect(historyActionVerbV1(record("other","undo"), "editor")).toBeNull(); expect(historyActionVerbV1(record("editor","undo",2), "editor")).toBeNull(); expect(historyActionVerbV1(record("editor","undo",1,"change"), "editor")).toBeNull(); expect(historyActionVerbV1(record("editor","commitCheckpoint"), "editor")).toBeNull(); expect(historyActionVerbV1(record("editor","undo"), undefined)).toBeNull(); });
 it("limits override and unbinding to the history panel", () => { const node=record("editor","undo"); expect(draw(node,true,{undo:"ctrl+alt+k"})).toContain("Control+Alt+K"); expect(draw(node,true,{undo:""})).toContain("unbound"); expect(draw(node,false,{undo:"ctrl+alt+k"})).toContain("inherit"); expect(draw(record("other","undo"),true,{undo:"ctrl+alt+k"})).toContain("inherit"); });
});
