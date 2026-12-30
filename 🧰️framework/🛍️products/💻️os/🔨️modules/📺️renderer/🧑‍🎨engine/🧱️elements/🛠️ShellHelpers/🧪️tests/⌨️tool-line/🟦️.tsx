/** ⌨️ The action line and the value rows of a keyed tool in the real Window: keys, clicks, focus, roles and announcements, driven by `🧫️fixtures/⌨️tool-line.json`. */
import "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts";
import { createShellScope, ShellScopeProvider, Window } from "@semio-tech/ui-react";
import { cleanup, render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { createMemoryStoragePort } from "../../../../../../../../../🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";
import { windowEngagementToSearchSpec, windowEngagementToSpec } from "../../🛣️route-and-chrome/🟦️.tsx";
import fixture from "../🧫️fixtures/⌨️tool-line.json";

const gestureRoot = {};

type Locale = "en" | "de";
type Sent = { readonly action: string; readonly value?: string };

let scopes = 0;
const action = (name: string, value?: string) => ({ action: name, args: value === undefined ? {} : { value } });

function Tool({ locale, echo, complaint, log }: { readonly locale: Locale; readonly echo: boolean; readonly complaint: boolean; readonly log: string[] }) {
  const [line, setLine] = React.useState("");
  const [marked, setMarked] = React.useState(0);
  const [running, setRunning] = React.useState(true);
  const onAction = (descriptor: unknown) => {
    const { action: name, args } = descriptor as { action: string; args: { value?: string } };
    const sent: Sent = { action: name, value: args.value };
    log.push(sent.value === undefined ? sent.action : `${sent.action}:${sent.value}`);
    if (sent.action === "input" && echo) setLine(sent.value!);
    if (sent.action === "submit") setLine("");
    if (sent.action === "select:value.next") setMarked((index) => (index + 1) % fixture.values.length);
    if (sent.action === "select:value.previous") setMarked((index) => (index + fixture.values.length - 1) % fixture.values.length);
    if (sent.action.startsWith("mark:")) setMarked(fixture.values.findIndex((value) => `mark:${value.event}` === sent.action));
    if (sent.action === "select:cancel") setRunning(false);
  };
  const engagement = {
    sessionActive: running,
    options: running ? fixture.values.map((value, index) => ({ id: `cad-value-${value.event}`, label: value.text[locale], pressed: index === marked, action: action(`mark:${value.event}`) })) : undefined,
    input: { id: "engagement-input", value: line, placeholder: fixture.placeholder[locale], onChange: action("input"), onSubmit: action("submit"), onAbort: action("abort"), onRepeatLast: action("repeat") },
    status: [{ id: "engagement-step", text: fixture.prompt[locale] }, ...(complaint ? [{ id: "engagement-result", text: fixture.complaint[locale] }] : [])],
    possibleEngagements: running ? fixture.transitions.map((row) => ({ ...row, action: action(`select:${row.id}`) })) : [],
  } as never;
  return (
    <Window id="tool-window" active engagement={windowEngagementToSpec(gestureRoot, engagement, onAction)} search={windowEngagementToSearchSpec(gestureRoot, engagement, onAction)}>
      <div data-engagement-viewport="" data-testid="viewport" tabIndex={0} />
      <input aria-label="Name" />
      <div role="dialog" aria-label="Settings">
        <button type="button">Apply</button>
      </div>
    </Window>
  );
}

function mount({ locale = "en", echo = true, complaint = false }: { readonly locale?: Locale; readonly echo?: boolean; readonly complaint?: boolean } = {}) {
  const log: string[] = [];
  const root = document.createElement("div");
  document.body.append(root);
  const scope = createShellScope({ shellId: `tool-line-${scopes++}`, storage: createMemoryStoragePort(), initialLocale: locale });
  scope.rootRef.current = root;
  scope.portalLayerRef.current = root;
  const view = render(
    <ShellScopeProvider scope={scope}>
      <Tool locale={locale} echo={echo} complaint={complaint} log={log} />
    </ShellScopeProvider>,
    { container: root },
  );
  const line = () => (view.queryByRole("combobox", { name: fixture.placeholder[locale] }) ?? view.queryByRole("textbox", { name: fixture.placeholder[locale] })) as HTMLInputElement | null;
  const unfold = () => view.container.querySelector<HTMLElement>('[id="framework.window.toolWindow.search.toggle"]')!;
  return { view, line, unfold, log, user: userEvent.setup() };
}

afterEach(() => {
  cleanup();
  document.body.replaceChildren();
});

describe("keys of a running tool", () => {
  for (const echo of [true, false])
    for (const row of fixture.keys)
      it(`${row.name}${echo ? "" : " before the program answers"}`, async () => {
        const { view, line, unfold, log, user } = mount({ echo });
        if (row.from === "line") {
          await user.click(unfold());
          await waitFor(() => expect(document.activeElement).toBe(line()));
        } else if (row.from === "field") await user.click(view.getByRole("textbox", { name: "Name" }));
        else if (row.from === "dialog") view.getByRole("button", { name: "Apply" }).focus();
        else view.getByTestId("viewport").focus();
        for (const [index, part] of row.type.split("{blur}").entries()) {
          if (index) view.getByTestId("viewport").focus();
          await user.keyboard(part);
        }
        expect(log).toEqual(row.sent);
        if (row.line !== undefined) expect(line()?.value).toBe(row.line);
        if (row.from === "viewport" && /\d/.test(row.type) && !row.type.includes("{blur}")) expect(document.activeElement).toBe(line());
      });
});

describe("value rows", () => {
  for (const locale of ["en", "de"] as const) {
    const names = fixture.values.map((value) => value.text[locale]);

    it(`are buttons named as written with their pressed state, folded and unfolded (${locale})`, async () => {
      const { view, user } = mount({ locale });
      expect(view.getByRole("button", { name: names[0], pressed: true })).toBeTruthy();
      expect(view.getByRole("button", { name: names[1], pressed: false })).toBeTruthy();
      await user.click(view.container.querySelector<HTMLElement>('[id="framework.window.toolWindow.engagement.toggle"]')!);
      expect(view.getByRole("button", { name: names[0], pressed: true })).toBeTruthy();
      expect(view.getByRole("button", { name: names[1], pressed: false })).toBeTruthy();
    });

    it(`are marked by a click or tap, which focuses the line (${locale})`, async () => {
      const { view, line, log, user } = mount({ locale });
      await user.pointer({ keys: "[TouchA]", target: view.getByRole("button", { name: names[1] }) });
      expect(log).toEqual(["mark:set.height"]);
      expect(view.getByRole("button", { name: names[1], pressed: true })).toBeTruthy();
      await waitFor(() => expect(document.activeElement).toBe(line()));
      await user.keyboard("5{Enter}");
      expect(log).toEqual(["mark:set.height", "input:5", "submit:5"]);
      expect(view.getByRole("button", { name: names[1], pressed: true })).toBeTruthy();
      expect(document.activeElement).toBe(line());
    });

    it(`announces the step and shows and announces ambiguous candidates (${locale})`, () => {
      const { view } = mount({ locale, complaint: true });
      const announced = view.getAllByRole("status").map((node) => node.textContent);
      expect(announced).toContain(fixture.prompt[locale]);
      expect(announced).toContain(fixture.complaint[locale]);
      expect(view.container.querySelector('[data-slot="window-tool-step-result"]')?.textContent).toBe(fixture.complaint[locale]);
    });
  }

  it("keep the focus in the line after a commit that ends the tool", async () => {
    const { view, line, unfold, log, user } = mount();
    await user.click(unfold());
    await waitFor(() => expect(document.activeElement).toBe(line()));
    await user.keyboard("{Escape}");
    expect(log).toEqual(["select:cancel"]);
    expect(document.activeElement).toBe(line());
    expect(view.queryByRole("combobox", { name: fixture.placeholder.en })).toBeNull();
    await user.keyboard("box{Enter}");
    expect(log.at(-1)).toBe("submit:box");
    expect(document.activeElement).toBe(line());
  });
});
