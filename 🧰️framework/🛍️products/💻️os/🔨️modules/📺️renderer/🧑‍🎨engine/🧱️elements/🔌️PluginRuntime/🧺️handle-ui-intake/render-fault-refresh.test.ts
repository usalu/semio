import { expect, test } from "bun:test";
import { encodeAppFrame } from "@semio-tech/framework-os";
import { encodePackValue } from "../../../../../../../../🔨️modules/🎁️packs/🟦️.ts";
import { createRetainedUiIntake } from "./🟦️.ts";
import cases from "./render-fault-cases.json" with { type: "json" };

const { instance, body, other, shown, locale } = cases.refresh;
const fault = cases.messages[1]!;
const faultEffect = { tag: "send-message", val: { target: { tag: "shell", val: instance }, payload: encodeAppFrame({ Error: { in_reply_to: null, fault: [...encodePackValue({ origin: "os", code: "ui.surface-render", message: fault.message, severity: "error" })], report: [] } }) } };

test("a reconciler fault replaces the shown content of its window with the notice, and only that window", async () => {
  const view = { hash: shown, revision: 1, root: 1 };
  const surfaces = new Map([body, other].map((key) => [`${instance}:${key}`, { view }]));
  const scope = { lifecycleByInstance: new Map([[instance, {}]]), uiOwnerByInstance: new Map([[instance, {}]]), uiSurfaceByInstance: new Map([[instance, surfaces]]), uiReadsByInstance: new Map(), turnOutcomes: { push: () => {} } };
  const { ownedUiRefreshResponse } = createRetainedUiIntake(scope as never, {} as never);
  const request = { windows: [body, other].map((key) => ({ key, hash: shown })), viewState: { locale } } as never;
  const refresh = async (effects: readonly unknown[]) => (await ownedUiRefreshResponse(instance, "actor", request, effects as never)).windows!;

  expect(await refresh([])).toEqual([{ key: body, hash: shown }, { key: other, hash: shown }]);
  const [faulted, kept] = await refresh([faultEffect]);
  expect(kept).toEqual({ key: other, hash: shown });
  expect(faulted!.hash).toBe(`render-fault:${locale}:1:${fault.reason}`);
  expect((faulted!.value as { children: { component: { value?: string } }[] }).children.slice(0, 2).map((child) => child.component.value)).toEqual([cases.notices[0]!.title, fault.reason]);
  expect((await refresh([]))[0]!.hash).toBe(faulted!.hash);
  surfaces.set(`${instance}:${body}`, { view: { ...view, revision: 2 } });
  expect((await refresh([]))[0]).toEqual({ key: body, hash: shown });
});

test("a render fault without a locale keeps both available languages", async () => {
  const view = { hash: shown, revision: 1, root: 1 };
  const surfaces = new Map([[`${instance}:${body}`, { view }]]);
  const scope = { lifecycleByInstance: new Map([[instance, {}]]), uiOwnerByInstance: new Map([[instance, {}]]), uiSurfaceByInstance: new Map([[instance, surfaces]]), uiReadsByInstance: new Map(), turnOutcomes: { push: () => {} } };
  const { ownedUiRefreshResponse } = createRetainedUiIntake(scope as never, {} as never);
  const request = { windows: [{ key: body, hash: shown }], viewState: {} } as never;
  const response = await ownedUiRefreshResponse(instance, "actor", request, [faultEffect] as never);
  const notice = response.windows![0]!.value as { children: { component: { value?: string } }[] };
  expect(notice.children[0]!.component.value).toBe(cases.notices[2]!.title);
});
