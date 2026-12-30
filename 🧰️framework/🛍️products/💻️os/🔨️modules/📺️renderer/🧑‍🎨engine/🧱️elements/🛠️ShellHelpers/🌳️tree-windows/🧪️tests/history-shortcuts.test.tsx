// @vitest-environment jsdom
import Ajv from "ajv";
import {render,cleanup} from "@semio-tech/ui-react/test";
import {useContext} from "react";
import {afterEach,expect,it,vi} from "vitest";
import {HistoryBodyScopeContext,HistoryShortcutSettingsContext,historyActionVerbV1,useHistoryShortcutV1} from "../history-shortcuts";
import fixture from "./history-shortcuts.json";
import type {UiNodeRecord} from "@semio-tech/framework";
afterEach(()=>cleanup());
const control = (row: typeof fixture.cases[number]) => ({
  component: {type: row.component ?? "button"}, bindings: row.bindings,
}) as unknown as UiNodeRecord;

it("classifies only activation bindings owned by the active history controller",()=>{
  const schema={type:"object",required:["cases"],properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["name","controller","bindings","expected"],properties:{name:{type:"string"},component:{enum:["button","treeItem"]},controller:{type:["string","null"]},bindings:{type:"array"},expected:{enum:["undo","redo",null]}}}}}};
  expect(new Ajv().validate(schema,fixture)).toBe(true);
  for(const row of fixture.cases)expect(historyActionVerbV1(control(row),row.controller) ?? null,row.name).toBe(row.expected);
});
it("defaults to no history scope or owner and preserves nested owner settings",()=>{
  const Probe=()=>{const body=useContext(HistoryBodyScopeContext),settings=useContext(HistoryShortcutSettingsContext);return <output>{JSON.stringify({body,settings})}</output>};
  const view=render(<><Probe/><HistoryBodyScopeContext.Provider value={true}><HistoryShortcutSettingsContext.Provider value={{controllerId:"raster",overrides:{undo:"ctrl+u"}}}><Probe/></HistoryShortcutSettingsContext.Provider></HistoryBodyScopeContext.Provider></>);
  expect([...view.container.querySelectorAll("output")].map(node=>JSON.parse(node.textContent!))).toEqual([{body:false,settings:null},{body:true,settings:{controllerId:"raster",overrides:{undo:"ctrl+u"}}}]);
});

it("publishes the effective history chord only in its owned History body",()=>{
  vi.spyOn(navigator,"platform","get").mockReturnValue("Linux x86_64");
  const record=control(fixture.cases[0]!);
  const Probe=()=>{const value=useHistoryShortcutV1(record);return <output>{value===undefined?"unowned":value===null?"unbound":value}</output>};
  const view=render(<><Probe/><HistoryBodyScopeContext.Provider value={true}><HistoryShortcutSettingsContext.Provider value={{controllerId:"raster",overrides:{}}}><Probe/></HistoryShortcutSettingsContext.Provider><HistoryShortcutSettingsContext.Provider value={{controllerId:"raster",overrides:{undo:"ctrl+u"}}}><Probe/></HistoryShortcutSettingsContext.Provider><HistoryShortcutSettingsContext.Provider value={{controllerId:"raster",overrides:{undo:""}}}><Probe/></HistoryShortcutSettingsContext.Provider><HistoryShortcutSettingsContext.Provider value={{controllerId:"other",overrides:{}}}><Probe/></HistoryShortcutSettingsContext.Provider></HistoryBodyScopeContext.Provider></>);
  expect([...view.container.querySelectorAll("output")].map(node=>node.textContent)).toEqual(["unowned","Control+Z","Control+U","unbound","unowned"]);
});

it("publishes both default Redo chords and honors a platform-specific override",()=>{
  vi.spyOn(navigator,"platform","get").mockReturnValue("Linux x86_64");
  const record=control(fixture.cases[1]!);
  const Probe=()=> <output>{useHistoryShortcutV1(record)}</output>;
  const view=render(<HistoryBodyScopeContext.Provider value={true}><HistoryShortcutSettingsContext.Provider value={{controllerId:"raster",overrides:{}}}><Probe/></HistoryShortcutSettingsContext.Provider><HistoryShortcutSettingsContext.Provider value={{controllerId:"raster",overrides:{redo:"ctrl+r"}}}><Probe/></HistoryShortcutSettingsContext.Provider></HistoryBodyScopeContext.Provider>);
  expect([...view.container.querySelectorAll("output")].map(node=>node.textContent)).toEqual(["Control+Shift+Z Control+Y","Control+R"]);
});
