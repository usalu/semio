/** 🧪️ A mounted view presents, answers a camera request with its latest report and reports again after a switch, never after it is gone. */
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { documentActivityForRootV1 } from "../../🟦️.ts";
import { useViewSignsV1 } from "../🟦️.ts";

afterEach(cleanup);

it("gives an opening its picture and its camera", async () => {
  const root = {}, activity = documentActivityForRootV1(root), first = vi.fn(), second = vi.fn();
  const View = ({ report }: { report: () => void }) => { useViewSignsV1(root, report); return null; };
  expect(activity.cameraThereV1(activity.currentSignsV1())).toBe(false);
  const view = render(<View report={first} />);
  await activity.currentSignsV1().presented;
  expect(activity.cameraThereV1(activity.currentSignsV1())).toBe(true);
  view.rerender(<View report={second} />);
  activity.askCameraV1();
  expect([first.mock.calls.length, second.mock.calls.length]).toEqual([0, 1]);
  const running = activity.documentSwitchesV1.begin("next");
  act(() => running.end());
  expect(second).toHaveBeenCalledTimes(2);
  view.unmount();
  activity.askCameraV1();
  expect(second).toHaveBeenCalledTimes(2);
});
