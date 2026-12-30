import React from "react";
import { render, cleanup } from "@semio-tech/ui-react/test";
import { afterEach, expect, it } from "vitest";
import { useWindowSurfaceMenuV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️surface-menu/🟦️.ts";
import { WindowInstanceIdContext } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
afterEach(cleanup);
it("binds the window and rejects results after surface replacement", async () => {
 let start!: ReturnType<typeof useWindowSurfaceMenuV1>, resolve!: (value: never[]) => void, seen: unknown;
 function Host({ id }: { id: string }) { start = useWindowSurfaceMenuV1("controller", id); return <div data-testid="surface"/>; }
 const view = render(<WindowInstanceIdContext.Provider value="w1"><Host id="s1"/></WindowInstanceIdContext.Provider>);
 const host = view.container.querySelector("[data-testid=surface]")!;
 const pending = start(host, async open => { seen = await open(async req => { expect(req.windowInstanceId).toBe("w1"); return new Promise(r => { resolve = r; }); }, { menu: { id: "nodeGraph", args: null } }, () => [], undefined); });
 view.rerender(<WindowInstanceIdContext.Provider value="w1"><Host id="s2"/></WindowInstanceIdContext.Provider>);
 resolve([]); await pending; expect(seen).toBeNull();
});
