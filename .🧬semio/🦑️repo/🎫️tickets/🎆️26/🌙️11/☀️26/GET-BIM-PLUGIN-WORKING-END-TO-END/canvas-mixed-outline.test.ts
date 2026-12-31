import { test, expect, mock } from "bun:test";
import { readFile } from "node:fs/promises";
const ui = await import("../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx");
const records = await import("../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🧩️records/🟦️.ts");
mock.module("@semio-tech/ui-react", () => ({ SharedBorderRow: ui.SharedBorderRow, useTranslation: () => ({ i18n: { language: "en" } }), windowChromeScrollClearanceVar: "--clearance" }));
mock.module("@semio-tech/framework", () => ({ canvas2dLayerRecords: records.canvas2dLayerRecords }));
const { SelectionOutlineV1, selectionOutlineV1, canvasOutlineStepV1, canvasOutlineSelectArgsV1, selectionOutlinePageActionV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🌳️outline/🟦️.tsx");
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/🌳️outline/";
const vectors = JSON.parse(await readFile(base + "mixed-vectors.json", "utf8"));
const expectedPostimage=Reflect.get(globalThis,Symbol.for("semio.canvasOutline.reviewExpected"));
if(expectedPostimage)test("the mixed selection tests use the exact reviewed candidate postimage",()=>{
 expect(Reflect.get(globalThis,Symbol.for("semio.canvasOutline.reviewLoaded"))).toBe(expectedPostimage);
});

test("mixed rows select their own target and preserve paging", () => {
 const outline = selectionOutlineV1(JSON.stringify(vectors.mixed)); expect(outline).not.toBeNull();
 for (const target of vectors.expectedTargets) { const result = canvasOutlineSelectArgsV1(outline!, { id: target.id, merge: "replace" }); expect(JSON.parse(result!.targets)).toEqual([target]); }
 expect(canvasOutlineStepV1(outline!, "wall-a", " ", false)?.select).toEqual({id:"wall-a",merge:"invertive"});
 expect(selectionOutlinePageActionV1(outline!,10)).toEqual({action:"page",args:{offset:10,anchor:"a"}});
 expect(canvasOutlineSelectArgsV1(outline!, {id:"missing",merge:"replace"})).toBeNull();
 expect(canvasOutlineSelectArgsV1({...vectors.mixed,rows:[vectors.mixed.rows[0],vectors.mixed.rows[0]]},{id:"wall-a",merge:"replace"})).toBeNull();
 expect(canvasOutlineSelectArgsV1({...vectors.mixed,granularity:"wrong"},{id:"wall-a",merge:"replace"})).toBeNull();
});
test("malformed mixed or duplicate identity fails closed", () => {
 const m = vectors.mixed;
 for (const o of [{...m,rows:[m.rows[0],{...m.rows[1],id:m.rows[0].id}]},{...m,rows:[{...m.rows[0],granularity:""}]},{...m,granularity:"wall"},{...m,rows:[{id:"a",label:"A",selected:false}]},{...m,mode:"other"}]) expect(selectionOutlineV1(JSON.stringify(o))).toBeNull();
 const h = selectionOutlineV1(JSON.stringify(vectors.homogeneous)); expect(h).not.toBeNull(); expect(JSON.parse(canvasOutlineSelectArgsV1(h!,{id:"door-a",merge:"replace"})!.targets)).toEqual([{granularity:"wall",id:"door-a"}]);
});
test("independent JSON schema accepts documented variants", async () => {
 const {default: Ajv2020}=await import("ajv/dist/2020.js"); const validate=new Ajv2020().compile(JSON.parse(await readFile(base+"mixed.schema.json","utf8")));
 expect(validate(vectors.mixed)).toBe(true); expect(validate(vectors.homogeneous)).toBe(true); expect(validate({...vectors.mixed,granularity:"wall"})).toBe(false); expect(validate({...vectors.mixed,rows:[{...vectors.mixed.rows[0],granularity:""}]})).toBe(false);
});

test("mixed listbox dispatches each row target through keyboard and pointer", async () => {
 const { JSDOM } = await import("jsdom"), React = await import("react");
 const dom = new JSDOM("<!doctype html><html><body><div id=app></div></body></html>");
 const names = ["window","document","navigator","Node","Element","HTMLElement","Event","KeyboardEvent","MouseEvent"];
 const originals = new Map(names.map(name => [name, Object.getOwnPropertyDescriptor(globalThis, name)]));
 for (const name of names) Object.defineProperty(globalThis, name, { value: (dom.window as any)[name], configurable: true, writable: true });
 (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
 const { createRoot } = await import("react-dom/client"); const root = createRoot(document.getElementById("app")!);
 const actions: any[] = [];
 try {
  await React.act(async () => root.render(React.createElement(SelectionOutlineV1, {outline:selectionOutlineV1(JSON.stringify({...vectors.mixed,total:vectors.mixed.rows.length,before:null,after:null})),onAction:(action:string,args:unknown)=>actions.push({action,args}),onLeave:()=>{}})));
  const trigger = Array.from(document.querySelectorAll("button")).find(button => button.textContent?.trim() === vectors.mixed.label);
  expect(trigger?.getAttribute("aria-expanded")).toBe("false");
  await React.act(async () => { trigger!.click(); });
  const list=document.querySelector<HTMLElement>("[role=listbox]")!;
  expect(document.activeElement).toBe(list); const options=Array.from(document.querySelectorAll<HTMLElement>("[role=option]")); expect(options.length).toBe(2);
  await React.act(async () => { list.focus(); list.dispatchEvent(new KeyboardEvent("keydown",{key:"Home",bubbles:true})); });
  await React.act(async () => { list.dispatchEvent(new KeyboardEvent("keydown",{key:" ",bubbles:true})); });
  expect(JSON.parse(actions.at(-1).args.targets)).toEqual([vectors.expectedTargets[0]]); expect(actions.at(-1).args.merge).toBe("invertive");
  await React.act(async () => { options[1]!.click(); }); expect(JSON.parse(actions.at(-1).args.targets)).toEqual([vectors.expectedTargets[1]]); expect(actions.at(-1).args.merge).toBe("replace");
  const multi = Array.from(document.querySelectorAll("button")).find(button => button.textContent?.trim() === "Select multiple");
  expect(multi?.getAttribute("aria-pressed")).toBe("false");
  await React.act(async () => { multi!.click(); });
  expect(multi?.getAttribute("aria-pressed")).toBe("true");
  await React.act(async () => { options[0]!.click(); });
  expect(JSON.parse(actions.at(-1).args.targets)).toEqual([vectors.expectedTargets[0]]);
  expect(actions.at(-1).args.merge).toBe("invertive");
 } finally { await React.act(async () => root.unmount()); for(const name of names){const original=originals.get(name);if(original)Object.defineProperty(globalThis,name,original);else delete (globalThis as any)[name];} dom.window.close(); }
});
