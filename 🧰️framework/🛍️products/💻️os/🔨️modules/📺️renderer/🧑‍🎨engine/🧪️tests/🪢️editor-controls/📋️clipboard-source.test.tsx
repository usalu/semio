/** 📋️ Clipboard source selection is localized, safe by default and cancellable. */
import {act,cleanup,fireEvent,render} from "@semio-tech/ui-react/test";
import {uiI18n} from "@semio-tech/ui-react";
import {afterEach,expect,it,vi} from "vitest";
import {OpenWithPrompt,OpenWithPromptHostV1,chooseClipboardSourceV1} from "../../🧱️elements/🏛️ShellHost/🧭️open-with/🟦️.tsx";
import fixture from "./clipboard-source.json";

afterEach(()=>{cleanup();vi.unstubAllGlobals();});

for(const row of fixture) it("offers a localized clipboard source in "+row.locale,async()=>{
 await uiI18n.changeLanguage(row.locale);
 vi.stubGlobal("ResizeObserver",class{observe(){} unobserve(){} disconnect(){}});
 const host=new OpenWithPromptHostV1(),controller=new AbortController();
 const pending=chooseClipboardSourceV1(host,row.locale,controller.signal);
 const view=render(<OpenWithPrompt host={host} locale={row.locale}/>);
 expect(view.getByRole("dialog",{name:row.title})).toBeTruthy();
 expect(view.getByRole("radiogroup",{name:row.field})).toBeTruthy();
 const retained=view.getByRole("radio",{name:row.retained}) as HTMLInputElement,system=view.getByRole("radio",{name:row.system}) as HTMLInputElement;
 expect(retained.checked).toBe(true);expect(system.checked).toBe(false);
 fireEvent.click(view.getByRole("button",{name:row.submit}));expect(await pending).toBe("retained");
 let next!:Promise<"retained"|"system"|null>;act(()=>{next=chooseClipboardSourceV1(host,row.locale,controller.signal);});
 fireEvent.click(view.getByRole("radio",{name:row.system}));fireEvent.click(view.getByRole("button",{name:row.submit}));expect(await next).toBe("system");
 let dismissed!:Promise<"retained"|"system"|null>;act(()=>{dismissed=chooseClipboardSourceV1(host,row.locale,controller.signal);});
 fireEvent.click(view.getByRole("button",{name:row.cancel}));expect(await dismissed).toBeNull();
});

it("settles replaced, aborted, cancelled and invalid choices safely",async()=>{
 const host=new OpenWithPromptHostV1(),first=new AbortController(),second=new AbortController();
 const old=chooseClipboardSourceV1(host,"en",first.signal),oldId=host.snapshot()!.id;
 const current=chooseClipboardSourceV1(host,"de",second.signal);expect(await old).toBeNull();
 host.choose(oldId,"system");expect(host.snapshot()!.id).not.toBe(oldId);
 first.abort();expect(host.snapshot()).not.toBeNull();
 second.abort();expect(await current).toBeNull();expect(host.snapshot()).toBeNull();
 const cancelled=chooseClipboardSourceV1(host,"en",new AbortController().signal);host.cancel(host.snapshot()!.id);expect(await cancelled).toBeNull();
 const disposed=chooseClipboardSourceV1(host,"en",new AbortController().signal);host.dispose();expect(await disposed).toBeNull();
 const already=new AbortController();already.abort();expect(await chooseClipboardSourceV1(host,"en",already.signal)).toBeNull();
 expect(await chooseClipboardSourceV1({request:async()=>"unexpected"},"en",new AbortController().signal)).toBeNull();
});

it("does not assume a default language for an unknown locale",async()=>{
 const host=new OpenWithPromptHostV1(),controller=new AbortController();
 const pending=chooseClipboardSourceV1(host,"fr",controller.signal),view=host.snapshot()!;
 expect(view.options.map(option=>option.label)).toEqual([fixture.map(row=>row.retained).join(" | "),fixture.map(row=>row.system).join(" | ")]);
 controller.abort();expect(await pending).toBeNull();
});
