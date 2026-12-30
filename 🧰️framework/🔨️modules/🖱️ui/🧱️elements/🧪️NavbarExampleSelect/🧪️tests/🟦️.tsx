import * as React from "react";
import {render,cleanup} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import {expect,test,afterEach,vi} from "vitest";
import {NavbarExampleSelect} from "../🟦️.tsx";
import {UiI18nProvider} from "../../📚️I18n/⚛️context/🟦️.ts";
import {createShellI18nInstance,disposeShellI18nInstance} from "../../../🌐️i18n/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
afterEach(cleanup);

test("the selected example exposes its latest committed input", () => {
  const instance = createShellI18nInstance("en");
  const renderExample = (commitSequence?: number) => (
    <UiI18nProvider instance={instance}>
      <NavbarExampleSelect id="capability.fixture" value="demo" commitSequence={commitSequence}
        options={[{ id: "demo", label: "Demo", icon: "file" }]} onValueChange={() => {}} />
    </UiI18nProvider>
  );
  const view = render(renderExample());
  try {
    const trigger = view.getByRole("combobox");
    expect(trigger.getAttribute("data-commit-sequence")).toBeNull();
    view.rerender(renderExample(4));
    expect(trigger.getAttribute("data-commit-sequence")).toBe("4");
    view.rerender(renderExample(8));
    expect(trigger.getAttribute("data-commit-sequence")).toBe("8");
  } finally {
    view.unmount();
    disposeShellI18nInstance(instance);
  }
});

for(const row of fixture.cases)test(row.id+" offers only admitted source choices",async()=>{
 const instance=createShellI18nInstance(row.locale==="en"?"en":"de"),changed=vi.fn();const user=userEvent.setup();
 const view=render(<UiI18nProvider instance={instance}><NavbarExampleSelect id="capability.fixture" value={row.value} options={row.options.map(option=>({...option,icon:"file"as const}))} onValueChange={changed} documentName={"documentName"in row?row.documentName:undefined} {...("includeNoExample"in row?{includeNoExample:row.includeNoExample}:{})}/></UiI18nProvider>);
 try{
  const trigger=view.getByRole("combobox",{name:row.expected.label});expect(trigger.textContent?.trim()).toBe(row.expected.text);expect(trigger.getAttribute("aria-expanded")).toBe("false");
  await user.click(trigger);const options=view.getAllByRole("option");expect(options.map(option=>option.getAttribute("data-value"))).toEqual(row.expected.offered);
  const selected=options.find(option=>option.getAttribute("data-value")===row.select);expect(selected).toBeDefined();await user.click(selected!);expect(changed).toHaveBeenCalledExactlyOnceWith(row.expected.emitted);
 }finally{view.unmount();disposeShellI18nInstance(instance);}
});

test("lets go of the focus after a choice, so the next tool key reaches the drawing, and keeps it when nothing was chosen",async()=>{
 const instance=createShellI18nInstance("en"),user=userEvent.setup();
 const view=render(<UiI18nProvider instance={instance}><NavbarExampleSelect id="capability.fixture" value="demo" options={[{id:"demo",label:"Demo",icon:"file"},{id:"blank",label:"Blank",icon:"file"}]} onValueChange={()=>{}}/></UiI18nProvider>);
 try{
  const trigger=view.getByRole("combobox");
  await user.click(trigger);await user.keyboard("{Escape}");expect(document.activeElement).toBe(trigger);
  await user.click(trigger);await user.click(view.getByRole("option",{name:"Blank"}));expect(document.activeElement).toBe(document.body);
  await user.keyboard("r");expect(view.queryByRole("listbox")).toBeNull();
  await user.click(trigger);await user.keyboard("{Escape}");expect(document.activeElement).toBe(trigger);
 }finally{view.unmount();disposeShellI18nInstance(instance);}
});
