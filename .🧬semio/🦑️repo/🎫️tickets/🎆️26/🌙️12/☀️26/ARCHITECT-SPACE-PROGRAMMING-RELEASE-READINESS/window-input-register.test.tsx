import { test, expect, vi } from "vitest";
import { createElement } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚛️react-port/🟦️.ts";
import { render, act, cleanup } from "@semio-tech/ui-react/test";
import { WindowActiveUtilityContext, useWindowInputRegisterV1, beginActiveInput } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { windowInputReadersV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🖱️input-registers/🟦️.ts";
import fixture from "./window-input-register.json";
function cell(initial:string|null){let value=initial,generation=0;const listeners=new Set<()=>void>();return {read:()=>({value,generation}),subscribe:(f:()=>void)=>{listeners.add(f);return()=>listeners.delete(f)},write:(next:string|null)=>{value=next;generation++;for(const f of listeners)f()}}}
test("surface register identity and both settlement notifications",()=>{
 const utility=cell(fixture.utility),tool=cell(fixture.tool),readers=windowInputReadersV1(utility,tool),owner={surfaceId:fixture.surface,utilityId:undefined,read:readers.readWindowUtility,readTool:readers.readTool};
 let chosen:ReturnType<typeof useWindowInputRegisterV1>;function View({surface}:{surface:string}){chosen=useWindowInputRegisterV1(surface);return null}
 const view=render(createElement(WindowActiveUtilityContext.Provider,{value:owner},createElement(View,{surface:fixture.other})));expect(chosen!).toBeNull();
 view.rerender(createElement(WindowActiveUtilityContext.Provider,{value:owner},createElement(View,{surface:fixture.surface})));expect(chosen!).toBe(owner);
 const changed=vi.fn();const off=chosen!.readTool!.subscribe!(changed);act(()=>tool.write(fixture.next));expect(changed).toHaveBeenCalledTimes(1);expect(chosen!.readTool!().value).toBe(fixture.next);
 const settle=beginActiveInput(tool);expect(chosen!.readTool!().pending).toBe(true);act(()=>settle());expect(changed).toHaveBeenCalledTimes(2);expect(chosen!.readTool!().pending).toBe(false);off();cleanup();
});
