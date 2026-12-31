import { act, render, within } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { importOutcomeV1 } from "../../🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🛬️import-outcome/🟦️.ts";
import cases from "./feedback.json";
import { uniqueProgramDocumentV1 } from "../../🧱️elements/🏛️ShellHost/🪟️spawned-program/document-owner.ts";
import { windowDocumentScopeV1 } from "../../🧱️elements/🏛️ShellHost/📋️panel-hosting/🪪️window-identity/🟦️.ts";

it("resolves the same unique document for window identity and imported originals", () => {
  const entry = (owner: typeof cases.owner) => ({
    session: { pluginId: owner.plugin, instanceId: owner.instance, app: { id: owner.app } },
    scope: { spaceId: owner.plugin, documentId: owner.app },
  });
  const expected = entry(cases.owner);
  const owner = { pluginId: cases.owner.plugin, appId: cases.owner.app, instanceId: cases.owner.instance };
  const others = cases.others.filter(change => !("window" in change)).map(change => entry({ ...cases.owner, ...change }));
  for (const entries of [others, [...others, expected], [expected, ...others, expected]]) {
    const matches = entries.filter(row => row === expected);
    const selected = matches.length === 1 ? expected : null;
    expect(uniqueProgramDocumentV1(entries, owner)).toBe(selected);
    expect(windowDocumentScopeV1(entries, owner)).toEqual(selected?.scope ?? null);
  }
});
import { diagnosticSentenceV1 } from "../../🧱️elements/🛠️ShellHelpers/🗯️fault-sentences/🟦️.ts";
import { settledFaultNoticeV1 } from "../../🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";
import { currentShellLocaleV1, syncShellLabelLocale } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { serviceRefusalTextV1 } from "../../🧱️elements/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🗣️refusal/🟦️.ts";
import { PendingPictureV1, showPendingImportV1 } from "../../🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";

it("translates service availability without swallowing execution or ownership errors", () => {
  for (const { code, en, de } of cases.service) {
    expect(serviceRefusalTextV1(new Error(code), "en-US")).toBe(en);
    expect(serviceRefusalTextV1(new Error(code), "de")).toBe(de);
    expect(serviceRefusalTextV1(new Error(code), "fr")).toBe(en+" | "+de);
  }
  for (const code of cases.unknown) expect(serviceRefusalTextV1(new Error(code), "en")).toBeNull();
});

it("shows progress and cancellation only inside the importing editor", () => {
  const shell = {}, cancel = vi.fn(), owner = cases.owner;
  const view = render(<>
    <PendingPictureV1 shell={shell} owner={owner} locale="de" />
    <PendingPictureV1 shell={{}} owner={owner} locale="en" />
    {cases.others.map((other, index) => <PendingPictureV1 key={index} shell={shell} owner={{...owner, ...other}} locale="en" />)}
  </>);
  const ui = within(view.container);
  const show = (name: string) => showPendingImportV1({ shell, owner, name, preview: "data:image/png;base64,AA==", current: () => true, cancel });
  let first!: ReturnType<typeof show>, second!: ReturnType<typeof show>;
  vi.useFakeTimers({toFake: ["setTimeout", "clearTimeout", "performance"]});
  act(() => { first = show("one.png"); second = show("two.png"); });
  try {
    act(() => first.drop());
    expect(view.container.querySelector("img")?.getAttribute("src")).toBe("data:image/png;base64,AA==");
    for (const { fraction, value } of cases.progress) {
      act(() => second.sent(fraction));
      if (value === 85) {
        expect(ui.getByRole("progressbar", { name: /two.png/ }).getAttribute("value")).toBe("0.25");
        act(() => vi.advanceTimersByTime(100));
      }
      expect(ui.getByRole("progressbar", { name: /two.png/ }).getAttribute("value")).toBe(value === 100 ? null : String(value / 100));
      expect(ui.getAllByRole("progressbar")).toHaveLength(1);
    }
    act(() => ui.getByRole("button", { name: "Import abbrechen · two.png" }).click());
    expect(cancel).toHaveBeenCalledOnce();
    expect(ui.queryByRole("progressbar")).toBeNull();
    let current = true;
    act(() => { second = showPendingImportV1({ shell, owner, name: "stale.png", preview: "", current: () => current, cancel }); });
    expect(view.container.querySelector("img")).toBeNull();
    current = false;
    act(() => ui.getByRole("button", { name: "Import abbrechen · stale.png" }).click());
    expect(cancel).toHaveBeenCalledOnce();
    expect(ui.queryByRole("progressbar")).toBeNull();
  } finally {
    act(() => second.drop());
    view.unmount();
    vi.useRealTimers();
  }
});

it("uses the same availability notice when an operation settles late", () => {
  const prior = currentShellLocaleV1();
  try {
    for (const locale of ["en", "de"] as const) {
      syncShellLabelLocale(locale);
      for (const row of cases.service) {
        expect(diagnosticSentenceV1({ code: row.code, message: "technical" }, locale)).toBe(row[locale]);
        expect(settledFaultNoticeV1({ code: row.code }, undefined, "native")).toEqual({
          text: row[locale], kind: "info", code: row.code,
        });
        expect(settledFaultNoticeV1({ code: row.code, severity: "warning" }, undefined, "native").kind).toBe("warning");
      }
    }
  } finally {
    syncShellLabelLocale(prior);
  }
});

it.each(cases.outcomes)("checks document bytes after pending imports settle as $expected", async row => {
  const wait = Promise.withResolvers<boolean>();
  const archive = (bytes: readonly number[]) => ({ parent_pack: Uint8Array.from(bytes), parent_spr: [], members: [] });
  const current = vi.fn(async () => archive(row.after));
  const result = importOutcomeV1([wait.promise], archive(row.before), current);
  expect(current).not.toHaveBeenCalled();
  wait.resolve(row.landed);
  expect(await result).toBe(row.expected);
  expect(current).toHaveBeenCalledOnce();
});
