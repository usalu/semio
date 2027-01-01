import { expect, mock, test } from "bun:test";
import { resolve } from "node:path";
import { JSDOM } from "jsdom";
import React, { act } from "react";
import { createRoot } from "react-dom/client";

const folder = import.meta.dir;
const fixture = await Bun.file(folder + "/bim-outline-typeahead.cases.json").json();
const useWorkingTree = process.env.BIM_OUTLINE_TYPEAHEAD_SHARED === "live";
const recentFrozen = process.env.BIM_OUTLINE_TYPEAHEAD_SHARED === "frozen-paging";
const shared = process.env.BIM_OUTLINE_TYPEAHEAD_SHARED === "1";
const [postimage, manifestHash] = useWorkingTree ? ["d48e6933bab8c87ceb064f292f8afae208a5bb671c5a09615454e185e1593cc0","aa69d1f0b994669767a0de452ae324b86a0278da2bf93eec456c2aaeb893dae4"] : recentFrozen ? ["11f348431320743b21f29c3d5b81226030c5d8454de9157af8a78066e86c9d9c","eae924c5193cdc59e3bfabf72b18a1b60840f9ced7e7725407a744027dc9c75b"] : shared ? ["1415fe117e363fff9f0589252a63f31067074dff92c47f7e4fdf2fe14bb48175","482354d8928e571bb4f02ed6490a077a2ff8432073db7857009cb1597da51c1e"] : ["a8376adf308a4514cdd10c4a19743d5b99e665e9eb8cf715ab56d5abde5349cc","5cf6ce67e0519161e09fc7861e065520d40e738613c39a4ab03ee066355453e0"];
const reviewPath = useWorkingTree ? "/bim-outline-paging-shared-review.json" : recentFrozen ? "/bim-outline-paging-frozen-review.json" : shared ? "/bim-outline-typeahead-shared-review.json" : "/bim-outline-typeahead-review.json";
const reviewBytes = await Bun.file(folder + reviewPath).bytes();
const review = JSON.parse(new TextDecoder().decode(reviewBytes));
const [row] = review.changes;
const source = await Bun.file(useWorkingTree ? row.path : folder + "/🗑️generated/sheet-objects/" + row.after).text();
const modulePath = resolve(row.path);
const { SharedBorderRow } = await import(resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx"));
mock.module("@semio-tech/ui-react", () => ({
    SharedBorderRow,
    useTranslation: () => ({ i18n: { language: fixture.locale } }),
    windowChromeScrollClearanceVar: "--clearance",
}));
mock.module("@semio-tech/framework", () => ({ canvas2dLayerRecords: () => [] }));
if (!useWorkingTree) Bun.plugin({
    name: "exact outline review",
    setup(builder) {
        const name = modulePath.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        builder.onLoad({ filter: new RegExp("^" + name + "$") }, () => ({ contents: source, loader: "tsx" }));
    },
});
const { SelectionOutlineV1 } = await import(modulePath);

test("the keyboard test loads the reviewed outline and the accents match an independent collation oracle", () => {
    expect(Bun.SHA256.hash(reviewBytes, "hex")).toBe(manifestHash);
    expect(Bun.SHA256.hash(source, "hex")).toBe(postimage);
    const collator = new Intl.Collator(fixture.locale, { usage: "sort", sensitivity: "base" });
    for (const [prefix, input] of fixture.prefixes) expect(collator.compare(prefix, input)).toBe(0);
});

test("outline typeahead refines, wraps and cycles focus without selecting rows", async () => {
    const dom = new JSDOM("<!doctype html><html><body><div id=app></div></body></html>");
    const globals = ["window", "document", "navigator", "Node", "Element", "HTMLElement", "Event", "KeyboardEvent"];
    const originals = new Map([...globals, "IS_REACT_ACT_ENVIRONMENT"].map(name => [name, Object.getOwnPropertyDescriptor(globalThis, name)]));
    for (const name of globals) Object.defineProperty(globalThis, name, { value: Reflect.get(dom.window, name), configurable: true, writable: true });
    Object.defineProperty(globalThis, "IS_REACT_ACT_ENVIRONMENT", { value: true, configurable: true });
    const root = createRoot(document.getElementById("app")!);
    const actions: Array<{ action: string; args: Record<string, unknown> }> = [];
    const outline = {
        label: "Bauteile", hint: "Auswahl", domainId: "elements", total: fixture.rows.length, offset: 0,
        before: null, after: null, granularity: "element", summary: "5 Bauteile",
        page: { anchor: "a", action: "page", step: 64 }, rows: fixture.rows,
    };
    try {
        await act(async () => root.render(React.createElement(SelectionOutlineV1, {
            outline, onAction(action: string, args: Record<string, unknown>) { actions.push({ action, args }); }, onLeave() {},
        })));
        const list = document.querySelector<HTMLElement>("[role=listbox]")!;
        const active = () => document.getElementById(list.getAttribute("aria-activedescendant")!)?.getAttribute("data-outline-target");
        await act(async () => list.focus());
        for (const { key, ms, active: expected, handled, ...modifiers } of fixture.keys) {
            const event = new KeyboardEvent("keydown", { key, ...modifiers, bubbles: true, cancelable: true });
            Object.defineProperty(event, "timeStamp", { value: ms });
            await act(async () => list.dispatchEvent(event));
            expect(event.defaultPrevented, key).toBe(handled);
            expect(active(), key).toBe(expected);
        }
        expect(actions).toHaveLength(0);
        expect(document.activeElement).toBe(list);
        expect(document.querySelector('[aria-selected="true"]')?.getAttribute("data-outline-target")).toBe("start");
        await act(async () => list.dispatchEvent(new KeyboardEvent("keydown", { key: " ", bubbles: true, cancelable: true })));
        expect(actions).toHaveLength(1);
        expect(actions[0]!.action).toBe("interactionSelect");
        expect(JSON.parse(String(actions[0]!.args.targets))).toEqual([{ granularity: "element", id: "south" }]);
    } finally {
        await act(async () => root.unmount());
        for (const [name, original] of originals) {
            if (original) Object.defineProperty(globalThis, name, original);
            else Reflect.deleteProperty(globalThis, name);
        }
        dom.window.close();
    }
});
