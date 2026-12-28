import { expect, test } from "bun:test";
import cases from "./zip-selector.json";
import { browserMediaInvocationV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️program-invocation/download-negotiation.ts";
for (const row of cases) test(JSON.stringify(row), () => {
 const args = row.hidden === null ? [] : [{ id: "retainedZipTransport", presentation: { kind: row.hidden ? "hidden" : "text" } }];
 const target = { pluginId: "plugin", app: { id: "app", commands: [{ id: "export", args }] } };
 const invocation = { address: { owner: { app: { pluginId: "plugin", appId: "app" } }, commandId: "export" }, arguments: { kept: 1 } };
 const output = browserMediaInvocationV1(invocation as never, target as never, { zip: row.available }) as typeof invocation;
 expect(output.arguments).toEqual(row.expected ? { kept: 1, retainedZipTransport: "retained-zip-v1" } : { kept: 1 });
 if (!row.expected) expect(output).toBe(invocation);
});

test("strips a forged transport from an unaddressed owner", () => {
 const invocation = { address: { owner: { app: { pluginId: "other", appId: "app" } }, commandId: "export" }, arguments: { kept: 1, retainedZipTransport: "forged" } };
 const target = { pluginId: "plugin", app: { id: "app", commands: [{ id: "export", args: [{ id: "retainedZipTransport", presentation: { kind: "hidden" } }] }] } };
 expect(browserMediaInvocationV1(invocation as never, target as never, { zip: true }).arguments).toEqual({ kept: 1 });
});
