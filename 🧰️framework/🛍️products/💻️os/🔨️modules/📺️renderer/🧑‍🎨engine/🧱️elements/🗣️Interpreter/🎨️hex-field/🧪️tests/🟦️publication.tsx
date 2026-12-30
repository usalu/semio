// @vitest-environment jsdom
/** 🎨️ A late colour publication must not erase the next typed colour. */
import userEvent from "@testing-library/user-event";
import { act, cleanup, render, waitFor } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../🧱️node-tree/🟦️.tsx";
import { HexColourField } from "../🟦️.tsx";
import fixture from "./🔣️publication.json";

vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useLabel: (key: string) => key }));
afterEach(cleanup);

it("retains a newer typed draft when an earlier colour is published", async () => {
  const user = userEvent.setup();
  const commit = vi.fn();
  const field = (value: string, owner = "layer-a") => <HexColourField key={owner} id="fill" value={value} label="Fill" disabled={false} onCommit={commit} />;
  const view = render(field(fixture.initial));
  const input = view.getByRole("textbox") as HTMLInputElement;
  await user.clear(input); await user.type(input, fixture.first); await user.keyboard("{Enter}");
  expect(commit).toHaveBeenCalledExactlyOnceWith(fixture.first);
  await user.clear(input); await user.type(input, fixture.newDraft);
  view.rerender(field(fixture.first));
  expect(input.value).toBe(fixture.newDraft);
  await user.keyboard("{Enter}");
  expect(commit.mock.calls.map(call => call[0])).toEqual([fixture.first, fixture.newDraft]);
  await user.clear(input); await user.type(input, "#ff");
  view.rerender(field(fixture.other, "layer-b"));
  expect((view.getByRole("textbox") as HTMLInputElement).value).toBe(fixture.other);
});


it("retains an invalid draft and its refusal until Escape restores the latest colour", async () => {
  const user = userEvent.setup();
  const commit = vi.fn();
  const field = (value: string) => <HexColourField id="fill" value={value} label="Fill" disabled={false} onCommit={commit} />;
  const view = render(field(fixture.initial));
  const input = view.getByRole("textbox") as HTMLInputElement;
  await user.clear(input); await user.type(input, "#12"); await user.keyboard("{Enter}");
  expect(input.getAttribute("aria-invalid")).toBe("true");
  view.rerender(field(fixture.other));
  expect(input.value).toBe("#12");
  expect(input.getAttribute("aria-invalid")).toBe("true");
  await user.keyboard("{Escape}");
  expect(input.value).toBe(fixture.other);
  expect(input.getAttribute("aria-invalid")).toBeNull();
  expect(commit).not.toHaveBeenCalled();
  view.rerender(field(fixture.first));
  expect(input.value).toBe(fixture.first);
});


it("keeps drafts for one authored target and resets them when the target changes", async () => {
  const user = userEvent.setup();
  const store = new UiDocumentStore("hex-owner-law");
  const node = (value: string, layer: string) => ({ id: 0, key: "fill", component: { type: "input", kind: "color", value, commit: "blur" }, accessibility: { label: "Fill", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: "setValue", args: { layer }, capability: null }], layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, activity: "idle", disabled: false, transition: null, menu: null, children: [] }) as any;
  const publish = (revision: number, value: string, layer: string) => store.loadSnapshot({ surface: "hex-owner-law", revision, root: 0, nodes: [node(value, layer)], layoutEpoch: 0n });
  publish(0, fixture.initial, "a");
  const view = render(<UiNodeView store={store} id={0} context={{ store, onAction: () => {}, onIntent: () => {} }} />);
  const input = view.container.querySelector<HTMLInputElement>("input[type=text]")!;
  await user.clear(input); await user.type(input, fixture.newDraft);
  await act(async () => { publish(1, fixture.first, "a"); });
  await waitFor(() => expect(input.value).toBe(fixture.newDraft));
  await act(async () => { publish(2, fixture.other, "b"); });
  await waitFor(() => expect(view.container.querySelector<HTMLInputElement>("input[type=text]")!.value).toBe(fixture.other));
});
