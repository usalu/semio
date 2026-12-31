/** 🪟️ A window is noted as activated once: activating it again after the pane was deactivated costs no command. */
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it } from "vitest";
import { useEffectiveModeLayoutState } from "../../🟦️.tsx";
import { createWindowMountRegistryV1 } from "../../../../⌨️window-scope/mount.ts";

afterEach(cleanup);

it("notes a window activation only when another window than the last noted one is activated", () => {
  const noted: unknown[] = [];
  const ref = <T,>(current: T) => ({ current });
  let change: (windowId: string | null) => void = () => {};
  const args = {
    shellLayout: { kind: "stack", children: [] },
    session: null,
    extraWindowInstances: [],
    appLabelsOverlay: {},
    effectiveModeLayoutRef: ref(null),
    mountedWindowIdsRef: ref(new Set()),
    sessionRef: ref(null),
    unmountedSkippedWindowBodiesRef: ref(new Map()),
    mountedWindowOwnersRef: createWindowMountRegistryV1(),
    spawnedWorkspacesRef: ref(null),
    dispatch: () => {},
    noteShellCommand: (_: string, __: unknown, detail: { windowId: string }) => void noted.push(detail.windowId),
  } as unknown as Parameters<typeof useEffectiveModeLayoutState>[0];
  const Probe = () => {
    change = useEffectiveModeLayoutState(args).handleActiveWindowChange;
    return null;
  };
  render(<Probe />);
  act(() => {
    for (const windowId of ["plan", null, "plan", "world", "world", null, "plan"]) change(windowId);
  });
  expect(noted).toEqual(["plan", "world", "plan"]);
});
