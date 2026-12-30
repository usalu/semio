import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { encodeWindowActionInvocation } = await import(pathToFileURL(resolve(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️window-invocation/🟦️.ts")).href);

for (const appId of ["editor", "reader"]) {
  test(`${appId} Find input encodes the requested controls window`, () => {
    const session = { pluginId: "stdio.pdf", instanceId: 7, app: { id: appId, defaultModeId: "read", modes: [{ id: "read" }], windowKinds: [{ id: "pdf.view", bodyKey: "controls" }] }, viewState: { activeModeId: "read", windowId: "pdf.view", activeWindowKindId: "pdf.view" } };
    const action = { controllerId: "pdf", action: "set-query", args: { text: "A" } };
    const base = JSON.parse(encodeWindowActionInvocation(session, action));
    expect(base.address.windowInstanceId).toBe("pdf.view");
    expect(base.address.windowKindId).toBe("pdf.view");
    expect(base.arguments).toEqual({ text: "A", windowId: "pdf.view" });
    const extra = JSON.parse(encodeWindowActionInvocation(session, action, [{ id: "find-2", windowKindId: "pdf.view" }], "find-2"));
    expect(extra.address.windowInstanceId).toBe("find-2");
    expect(extra.address.windowKindId).toBe("pdf.view");
    expect(extra.arguments.windowId).toBe("find-2");
  });
}
