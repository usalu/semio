import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🔣️.schema.json" with {type:"json"};
import {SpawnedWorkspaceStoreV1} from "../🟦️.ts";
import { removeWindow, type WindowLayoutDropZone, type WindowLayoutNode } from "@semio-tech/ui-layout";

test("a spawned layout is owned, projected, and generation checked",()=>{
 expect(new Ajv().validate({type:"object",required:["kinds","layout","binding","slot","expected","templateDrop"],properties:{kinds:{type:"array"},layout:{type:"object"},binding:{type:"object"},slot:{type:"object"},expected:{type:"array"},templateDrop:{type:"object"}},additionalProperties:false},fixture)).toBe(true);
 const store=new SpawnedWorkspaceStoreV1(), binding=fixture.binding, slot={kind:"ephemeral" as const,slotId:fixture.slot.slotId}, layout=structuredClone(fixture.layout) as WindowLayoutNode;
 const seeded=store.seed(binding,slot,layout,fixture.kinds,"edit");
 expect(store.read(binding)).toBe(seeded);
 expect(Object.isFrozen(seeded.layout)).toBe(true);
 expect(Object.isFrozen(seeded.windows[0])).toBe(true);
 expect(()=>{(seeded.layout as {kind:string}).kind="window"}).toThrow();
 expect(()=>{(seeded.windows as unknown[]).push({})}).toThrow();
 (layout as {kind:string}).kind="window";
 expect(seeded.layout.kind).toBe("split");
 (layout as {kind:string}).kind="split";
 expect(seeded.windows.map(window=>window.id)).toEqual(fixture.expected);
 const {windows, ...wire}=seeded; expect(new Ajv({strict:false}).validate(schema,wire)).toBe(true);
 const other={...binding,id:"spawned-2",instanceId:4}; store.seed(other,{kind:"ephemeral",slotId:"slot-2"},layout,fixture.kinds,"edit");
 expect(store.read({...binding,instanceId:4})).toBeUndefined();
 expect(()=>store.seed({...binding,instanceId:4},slot,layout,fixture.kinds,"edit")).toThrow("stale");
 const next=store.replace(binding,0,layout,"table",2);
 expect(next.generation).toBe(1);
 expect(store.read(binding)).toBe(next);
 expect(next).not.toBe(seeded);
 expect(store.read(other)?.generation).toBe(0);
 expect(()=>{(next.layout as {kind:string}).kind="window"}).toThrow();
 expect(store.read(binding)?.layout.kind).toBe("split");
 expect(()=>store.replace(binding,0,layout,null,2)).toThrow("stale");
 expect(store.seed(binding,slot,layout,fixture.kinds,"edit").generation).toBe(1);
 expect(store.retire({...binding,instanceId:4})).toBe(false);
 expect(store.retire(binding)).toBe(true);
 expect(store.read(other)?.windows.map(window=>window.id)).toEqual(fixture.expected);
});

test("unknown and duplicate windows are refused",()=>{
 const store=new SpawnedWorkspaceStoreV1(), binding=fixture.binding, slot={kind:"ephemeral" as const,slotId:fixture.slot.slotId};
 for(const layout of [{kind:"window",windowKindId:"missing"},{kind:"window",windowKindId:"table",instanceId:"bad::id"},{kind:"stack",children:[{kind:"window",windowKindId:"table"},{kind:"window",windowKindId:"table"}]},{kind:"split",axis:"horizontal",children:[]}]) expect(()=>store.seed(binding,slot,layout as WindowLayoutNode,fixture.kinds,"edit")).toThrow();
 expect(()=>store.seed(binding,slot,fixture.layout as WindowLayoutNode,fixture.kinds,"edit","missing")).toThrow();
});

test("dropping and closing a grid preserves its owning workbook and consumes its window identity", () => {
  const store = new SpawnedWorkspaceStoreV1();
  const { binding, expected, kinds, templateDrop } = fixture;
  const layout = fixture.layout as WindowLayoutNode;
  const target = templateDrop.target as WindowLayoutDropZone;
  const first = store.seed(binding, { kind: "ephemeral", slotId: fixture.slot.slotId }, layout, kinds, "edit");
  const otherBinding = { ...binding, id: "spawned-2", instanceId: 4 };
  const other = store.seed(otherBinding, { kind: "ephemeral", slotId: "slot-2" }, layout, kinds, "edit");
  const dropped = store.dropTemplate(binding, first.generation, { windowKindId: templateDrop.windowKindId }, target);
  expect(dropped.activeWindowId).toBe(templateDrop.addedId);
  expect(dropped.windows.map(window => window.id)).toEqual([...expected, templateDrop.addedId]);
  expect(store.read(otherBinding)).toBe(other);
  const { windows, ...wire } = dropped;
  expect(new Ajv({ strict: false }).validate(schema, wire)).toBe(true);
  expect(() => store.dropTemplate(binding, first.generation, { windowKindId: templateDrop.windowKindId }, target)).toThrow("stale");
  const closed = store.replace(binding, dropped.generation, removeWindow(dropped.layout, templateDrop.addedId)!, "table", dropped.nextWindowOrdinal);
  expect(closed.windows.map(window => window.id)).toEqual(expected);
  const reopened = store.dropTemplate(binding, closed.generation, { windowKindId: templateDrop.windowKindId }, target);
  expect(reopened.activeWindowId).toBe(templateDrop.nextId);
});
