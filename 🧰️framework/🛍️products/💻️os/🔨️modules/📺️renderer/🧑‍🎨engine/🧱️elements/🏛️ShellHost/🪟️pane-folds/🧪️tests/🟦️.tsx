// @vitest-environment jsdom
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { afterEach, expect, test } from "vitest";
import { useKeptPaneFoldsV1 } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };
afterEach(cleanup);
test("pane folds are immediate, scoped and retained across remount", () => {
 const storage = createMemoryStoragePort();
 function Probe() { const folds = useKeptPaneFoldsV1(storage); return <><output data-testid="state">{JSON.stringify([folds.folded(law.app,law.window,"measures") ?? null, folds.folded(law.app,law.window,"utilityBar") ?? null, folds.folded(law.otherApp,law.window,"measures") ?? null, folds.folded(law.app,law.otherWindow,"measures") ?? null])}</output><button onClick={() => folds.fold(law.app,law.window,"measures",true)}>fold</button><button onClick={() => folds.fold(law.app,law.window,"utilityBar",false)}>unfold</button></>; }
 const view=render(<Probe/>); const state=()=>JSON.parse(view.container.querySelector("output")!.textContent!);
 expect(state()).toEqual([null,null,null,null]);fireEvent.click(view.getByRole("button",{name:"fold"}));expect(state()).toEqual([true,null,null,null]);fireEvent.click(view.getByRole("button",{name:"unfold"}));expect(state()).toEqual([true,false,null,null]);view.unmount();
 const again=render(<Probe/>);expect(JSON.parse(again.container.querySelector("output")!.textContent!)).toEqual([true,false,null,null]);
});
test("folds remain interactive when storage refuses writes", () => {
 const storage={get:()=>null,set:()=>{throw new Error("blocked")},remove:()=>{}};
 function Probe() {const folds=useKeptPaneFoldsV1(storage);return <button onClick={()=>folds.fold(law.app,law.window,"measures",true)}>{String(folds.folded(law.app,law.window,"measures"))}</button>}
 const view=render(<Probe/>);fireEvent.click(view.getByRole("button"));expect(view.getByRole("button").textContent).toBe("true");
});
