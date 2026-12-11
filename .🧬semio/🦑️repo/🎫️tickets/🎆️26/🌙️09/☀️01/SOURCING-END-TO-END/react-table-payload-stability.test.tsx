// @vitest-environment jsdom
import React from "react";
import { afterEach, expect, it, vi } from "vitest";
import { cleanup, render } from "@semio-tech/ui-react/test";
import { Table } from "@semio-tech/ui-react";
import { fireEvent } from "@testing-library/react";
import { probeTableHorizontalScroll } from "./sourcing-table-horizontal.ts";
import { TableHost } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📊️Table/🟦️.tsx";

afterEach(() => { cleanup(); vi.restoreAllMocks(); });
it("does not reparse unchanged table payloads across selection updates", () => {
 const columnsJson = JSON.stringify([{id:"name",label:"Name"}]);
 let rowsJson = JSON.stringify(Array.from({length:200}, (_,i)=>({id:`kind-${i}`,name:`Item ${i}` })));
 const scene = (selectionJson:string) => ({ type:"componentScene",surfaceId:"table",controllerId:"sourcing",componentKind:"table",table:{ columnsJson, rowsJson, selectionJson } }) as never;
 const onAction = vi.fn();
 const parse = vi.spyOn(JSON,"parse");
 const view = render(<TableHost node={scene('{"selectedIds":[]}')} onAction={onAction} />);
 const count = (value:string) => parse.mock.calls.filter(([arg])=>arg===value).length;
 const before = [count(columnsJson),count(rowsJson)];
 expect(before[0]).toBeGreaterThan(0); expect(before[1]).toBeGreaterThan(0);
 view.rerender(<TableHost node={scene('{"selectedIds":["kind-1"]}')} onAction={onAction} />);
 expect([count(columnsJson),count(rowsJson)]).toEqual(before);
 expect(view.container.querySelector('[data-row-id="kind-1"]')).toBeTruthy();
 rowsJson = JSON.stringify([{id:"replacement",name:"Replacement"}]);
 view.rerender(<TableHost node={scene('{"selectedIds":[]}')} onAction={onAction} />);
 expect(count(rowsJson)).toBeGreaterThan(0);
 expect(view.getByText("Replacement")).toBeTruthy();
 expect(view.container.querySelector('[data-row-id="kind-1"]')).toBeNull();
});

it("characterizes mounted rows and cell work after a selection update", () => {
 const rows = Array.from({length:200}, (_,i)=>({id:`kind-${i}`, name:`Item ${i}`}));
 const accessor = vi.fn((row: typeof rows[number]) => row.name);
 const columns = [{id:"name",header:"Name",accessor}];
 const onRowClick = vi.fn();
 const view = render(<Table data={rows} columns={columns} getRowId={row=>row.id} onRowClick={onRowClick} selectedRows={new Set()} />);
 expect(view.container.querySelectorAll("tbody tr")).toHaveLength(rows.length);
 const before = accessor.mock.calls.length;
 fireEvent.click(view.getByText("Item 1"));
 expect(onRowClick).toHaveBeenCalledTimes(1);
 view.rerender(<Table data={rows} columns={columns} getRowId={row=>row.id} onRowClick={onRowClick} selectedRows={new Set(["kind-1"])} />);
 expect(accessor.mock.calls.length-before).toBe(rows.length);
 expect(view.container.querySelector('[data-row-id="kind-1"]')?.getAttribute("data-active")).toBe("true");
});

it("stable accessor observes external state on a parent rerender", () => {
 const rows = [{id:"one"}];
 let current = "Before";
 const accessor = vi.fn(() => current);
 const columns = [{id:"name",header:"Name",accessor}];
 const view = render(<Table data={rows} columns={columns} getRowId={row=>row.id} selectedRows={new Set()} />);
 expect(view.getByText("Before")).toBeTruthy();
 const calls = accessor.mock.calls.length;
 current = "After";
 view.rerender(<Table data={rows} columns={columns} getRowId={row=>row.id} selectedRows={new Set(["one"])} />);
 expect(view.getByText("After")).toBeTruthy();
 expect(accessor.mock.calls.length).toBeGreaterThan(calls);
});

it("reuses explicitly immutable desktop cells while updating row selection and callbacks", () => {
 let rows = Array.from({length:100}, (_,i)=>({id:`kind-${i}`, name:`Item ${i}`}));
 const first = vi.fn(), second = vi.fn(), select = vi.fn();
 const makeColumn = (action: (id:string)=>void) => {
  const accessor = vi.fn((row: typeof rows[number]) => <button onClick={()=>action(row.id)}>{row.name}</button>);
  return { accessor, columns:[{id:"name",header:"Name",immutableAccessor:true as const,accessor}] };
 };
 const getRowId = (row: typeof rows[number]) => row.id;
 let def = makeColumn(first);
 const view = render(<Table data={rows} columns={def.columns} getRowId={getRowId} onRowClick={select} selectedRows={new Set()} />);
 const before = def.accessor.mock.calls.length;
 fireEvent.click(view.container.querySelector('[data-row-id="kind-1"]')!);
 expect(select).toHaveBeenCalledTimes(1);
 view.rerender(<Table data={rows} columns={def.columns} getRowId={getRowId} onRowClick={select} selectedRows={new Set(["kind-1"])} />);
 expect(def.accessor.mock.calls.length).toBe(before);
 expect(view.container.querySelector('[data-row-id="kind-1"]')?.getAttribute("data-active")).toBe("true");
 def = makeColumn(second);
 view.rerender(<Table data={rows} columns={def.columns} getRowId={getRowId} onRowClick={select} selectedRows={new Set(["kind-1"])} />);
 fireEvent.click(view.getByRole("button",{name:"Item 1"}));
 expect(second).toHaveBeenCalledWith("kind-1"); expect(first).not.toHaveBeenCalled();
 rows = [{id:"replacement",name:"Replacement"}];
 view.rerender(<Table data={rows} columns={def.columns} getRowId={getRowId} onRowClick={select} selectedRows={new Set()} />);
 expect(view.getByRole("button",{name:"Replacement"})).toBeTruthy();
});

it("TableHost keeps the current action and replaces changed cell data", () => {
 const first = vi.fn(), second = vi.fn();
 const columnsJson = JSON.stringify([{id:"actions",label:"Actions"}]);
 const data = (id:string) => JSON.stringify([{id,actions:{kind:"buttons",buttons:[{iconId:"plus",label:"Add",action:{controllerId:"owner",action:"add",args:{id}}}]}}]);
 const scene = (rowsJson:string, selectionJson:string) => ({type:"componentScene",surfaceId:"table",controllerId:"sourcing",componentKind:"table",table:{columnsJson,rowsJson,selectionJson}}) as never;
 const rowsJson = data("one");
 const view = render(<TableHost node={scene(rowsJson,'{"selectedIds":[]}')} onAction={first} />);
 view.rerender(<TableHost node={scene(rowsJson,'{"selectedIds":["one"]}')} onAction={second} />);
 fireEvent.click(view.getByRole("button",{name:"Add"}));
 expect(first).not.toHaveBeenCalled();
 expect(second).toHaveBeenCalledWith(expect.objectContaining({action:"add",args:{id:"one"}}));
 view.rerender(<TableHost node={scene(data("two"),'{"selectedIds":[]}')} onAction={second} />);
 fireEvent.click(view.getByRole("button",{name:"Add"}));
 expect(second).toHaveBeenLastCalledWith(expect.objectContaining({action:"add",args:{id:"two"}}));
});

it("mobile custom row retains current selection and callback independently of column accessors", () => {
 const width = window.innerWidth; Object.defineProperty(window, "innerWidth", { configurable:true, value:375 });
 try {
  const rows = [{id:"one",name:"One"}];
  const accessor = vi.fn((row: typeof rows[number]) => row.name);
  const columns = [{id:"name",header:"Name",immutableAccessor:true as const,accessor}];
  const first = vi.fn(), second = vi.fn();
  let suffix = "before";
  const renderMobileRow = (row: typeof rows[number], _index:number, selected:boolean, click:(event:React.MouseEvent)=>void) => <button aria-pressed={selected} onClick={click}>{row.name} {suffix}</button>;
  const getRowId = (row: typeof rows[number]) => row.id;
  const view = render(<Table data={rows} columns={columns} getRowId={getRowId} isMobile renderMobileRow={renderMobileRow} onRowClick={first} selectedRows={new Set()} />);
  expect(window.innerWidth).toBe(375);
  const original = view.getByRole("button",{name:"One before"});
  fireEvent.click(original); expect(first).toHaveBeenCalledTimes(1);
  suffix = "after";
  view.rerender(<Table data={rows} columns={columns} getRowId={getRowId} isMobile renderMobileRow={renderMobileRow} onRowClick={second} selectedRows={new Set(["one"])} />);
  const updated = view.getByRole("button",{name:"One after"});
  expect(updated.getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(updated); expect(second).toHaveBeenCalledTimes(1);
  expect(accessor).not.toHaveBeenCalled();
 } finally { Object.defineProperty(window, "innerWidth", { configurable:true, value:width }); }
});

for (const width of [390,768]) it(`routes keyboard row selection in a ${width}px table host`, () => {
 const prior = window.innerWidth; Object.defineProperty(window, "innerWidth", { configurable:true, value:width });
 try {
  const onAction = vi.fn();
  const node = {type:"componentScene",surfaceId:"sourcing-pool",controllerId:"sourcing",componentKind:"table",table:{
   columnsJson:JSON.stringify([{id:"name",label:"Name"},{id:"detail",label:"Detail"}]),
   rowsJson:JSON.stringify([{id:"beam-kvh-c24",name:"KVH",detail:"Long detail"}]),
   domainId:"sourcing.rows",domainGranularityId:"object",selectionJson:'{"selectedIds":[]}'
  }} as never;
  const view = render(<TableHost node={node} onAction={onAction} />);
  const row = view.container.querySelector<HTMLElement>('[data-row-id="beam-kvh-c24"]')!;
  const scroll = row.closest<HTMLElement>('[data-slot="scroll-area"]')!;
  expect(scroll.className).toContain("overflow-auto");
  row.focus(); expect(document.activeElement).toBe(row);
  fireEvent.keyDown(row,{key:"Enter"});
  expect(onAction).toHaveBeenLastCalledWith(expect.objectContaining({ action:"interactionSelect", args:expect.objectContaining({domainId:"sourcing.rows",method:"pick",targets:JSON.stringify([{granularity:"object",id:"beam-kvh-c24"}])}) }));
  fireEvent.keyDown(row,{key:" "});
  expect(onAction).toHaveBeenCalledTimes(2);
 } finally { Object.defineProperty(window, "innerWidth", { configurable:true, value:prior }); }
});

it("scroll probe checks the innermost host, resets it and rejects blocked overflow", () => {
 const outer = document.createElement("div"), host = document.createElement("div"), row = document.createElement("div");
 outer.dataset.slot = host.dataset.slot = "scroll-area"; host.style.overflowX = "auto"; outer.append(host); host.append(row); document.body.append(outer);
 Object.defineProperties(host,{ clientWidth:{configurable:true,value:100}, scrollWidth:{configurable:true,value:280} });
 let left = 37;
 Object.defineProperty(host,"scrollLeft",{configurable:true,get:()=>left,set:(value:number)=>{left = Math.max(0,Math.min(180,value));}});
 expect(probeTableHorizontalScroll(row)).toMatchObject({clientWidth:100,scrollWidth:280,max:180,reached:180,reset:0});
 expect(left).toBe(0);
 host.style.overflowX = "hidden"; left = 37;
 expect(()=>probeTableHorizontalScroll(row)).toThrow("not scrollable");
 expect(left).toBe(0);
 host.style.overflowX = "auto";
 Object.defineProperty(host,"scrollWidth",{configurable:true,value:100}); left = 20;
 expect(probeTableHorizontalScroll(row)).toMatchObject({max:0,reached:0,reset:0});
 outer.remove();
});
