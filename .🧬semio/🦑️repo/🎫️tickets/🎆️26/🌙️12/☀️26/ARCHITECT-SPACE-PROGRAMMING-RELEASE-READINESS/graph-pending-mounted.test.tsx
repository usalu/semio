import {afterEach,expect,test,vi} from "vitest";
import {act,cleanup,render} from "@semio-tech/ui-react/test";
import {createRef} from "react";
import fixture from "./graph-session-failure-cases.json";
import outline from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/♿️outline/🧫️fixtures/🔣️.json";
const loader=vi.hoisted(()=>({load:vi.fn()}));
vi.mock("@semio-tech/framework-os/modules/renderer/engine/elements/WasmSessionLoader",()=>({createGraphSession:loader.load}));
vi.mock("@semio-tech/framework/canvas/react-renderer",()=>({WasmCanvas:()=>null}));
import {WasmGraphSurface} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧭️wasm-graph-surface/🟦️.tsx";
afterEach(()=>{cleanup();vi.restoreAllMocks();loader.load.mockReset()});
test("mounted graph clears localized pending on engine completion and failure",async()=>{
 for(const row of fixture.locales)for(const outcome of ["ready","failure"]){
  const gate=Promise.withResolvers<any>();loader.load.mockReturnValueOnce(gate.promise);
  const view=render(<WasmGraphSurface scene={outline.scene as never} language={row.locale} surfaceId="graph" controllerId="app" editable={false} onAction={()=>{}} keyboardPort={createRef()} />);
  expect(view.container.querySelector('[data-graph-load-status][role="status"]')?.textContent).toBe(row.pending);
  await act(async()=>{if(outcome==="ready")gate.resolve({free:()=>{}});else gate.reject(Error("controlled graph failure"));await Promise.resolve()});
  expect(view.container.querySelector('[data-graph-load-status]')).toBeNull();
  if(outcome==="failure")expect(view.container.querySelector('[role="alert"]')?.textContent).toContain(row.message);else expect(view.container.querySelector('[role="alert"]')).toBeNull();
  view.unmount();
 }
});
