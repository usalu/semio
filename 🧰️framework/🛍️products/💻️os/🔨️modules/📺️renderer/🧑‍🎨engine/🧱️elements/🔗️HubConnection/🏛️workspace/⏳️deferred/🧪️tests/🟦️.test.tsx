/** 🧪️ The Hub workspace is imported only for an open surface. */
import * as React from "../../../../⚛️react-port/🟦️.ts";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import fixture from "./🔣️.json";
import { DeferredHubWorkspaceV1 } from "../🟦️.tsx";
import type { HubWorkspaceProps } from "../../🟦️.tsx";

const owner = vi.hoisted(() => ({ loads: 0, release: () => {} }));
vi.mock("../../🟦️.tsx", async () => {
  owner.loads++;
  await new Promise<void>(resolve => { owner.release = resolve; });
  return { HubWorkspace: ({ onClose }: HubWorkspaceProps) => <button onClick={onClose}>{fixture.readyLabel}</button> };
});
vi.mock("@semio-tech/ui-react", () => ({
  Button: ({ text, onClick }: { text: string; onClick: () => void }) => <button onClick={onClick}>{text}</button>,
  useLabel: (value: string) => value,
}));
vi.mock("../../../🌐️ui-labels/🟦️.ts", () => ({ hubUiLabel: (value: string) => value }));
afterEach(cleanup);

test("only activates the loaded Hub component for its surviving open owner", async () => {
  expect(owner.loads).toBe(fixture.beforeActivationLoads);
  const props: HubWorkspaceProps = {
    port: {} as HubWorkspaceProps["port"], locale: "en", activeSpaceId: null, onlineUserIds: [],
    onOpenSpace: vi.fn(), onClose: vi.fn(),
  };
  const first = render(<DeferredHubWorkspaceV1 {...props} />);
  expect(screen.getByRole("status").textContent).toBe(fixture.waitingLabel);
  await waitFor(() => expect(owner.loads).toBe(fixture.activeLoads));
  fireEvent.click(screen.getByRole("button", { name: fixture.dismissLabel }));
  expect(props.onClose).toHaveBeenCalledOnce();
  first.unmount();
  const next = { ...props, onClose: vi.fn() };
  render(<DeferredHubWorkspaceV1 {...next} />);
  await act(async () => owner.release());
  fireEvent.click(await screen.findByRole("button", { name: fixture.readyLabel }));
  expect(next.onClose).toHaveBeenCalledOnce();
  expect(owner.loads).toBe(fixture.activeLoads);
});
