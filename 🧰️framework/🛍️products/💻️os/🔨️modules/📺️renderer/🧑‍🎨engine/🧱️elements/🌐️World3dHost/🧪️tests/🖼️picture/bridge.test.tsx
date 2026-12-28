/** 🖼️ A request is served once, and cancellation prevents a pending download. */
// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { WorldPictureRequest, type WorldPictureStatus } from "../../🖼️picture/🟦️.tsx";
import scenario from "./bridge.json";

const mock = vi.hoisted(() => ({ capture: vi.fn(), download: vi.fn(), get: () => ({}) }));
vi.mock("../../🎨️mesh-render/🟦️.tsx", () => ({ useThree: (select: (state: { get: typeof mock.get }) => unknown) => select({ get: mock.get }) }));
vi.mock("../../🖼️picture/🟦️.ts", async (original) => ({ ...(await original<typeof import("../../🖼️picture/🟦️.ts")>()), renderWorldPicture: mock.capture }));
vi.mock("../../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", () => ({ downloadMediaExportBytes: mock.download }));

beforeEach(() => { vi.useFakeTimers({ toFake: ["requestAnimationFrame", "cancelAnimationFrame"] }); });
afterEach(() => { cleanup(); vi.useRealTimers(); vi.clearAllMocks(); });

const flushCapture = async () => {
  await act(async () => {
    vi.advanceTimersToNextFrame();
    vi.advanceTimersToNextFrame();
  });
};

it("skips the initial request and cancels a subsequent capture", async () => {
  let resolve!: (blob: Blob) => void;
  mock.capture.mockReturnValue(new Promise<Blob>((done) => { resolve = done; }));
  let status: WorldPictureStatus | null = null;
  const onStatus = (next: WorldPictureStatus | null) => { status = next; };
  const view = render(<WorldPictureRequest request={{ id: scenario.initialId }} onStatus={onStatus} />);
  expect(mock.capture).not.toHaveBeenCalled();
  view.rerender(<WorldPictureRequest request={{ id: scenario.requestId }} onStatus={onStatus} />);
  expect(status).not.toBeNull();
  expect(mock.capture).not.toHaveBeenCalled();
  await flushCapture();
  expect(mock.capture).toHaveBeenCalledTimes(1);
  act(() => (status as WorldPictureStatus | null)?.cancel());
  await act(async () => { resolve(new Blob(["png"])); await Promise.resolve(); });
  expect(mock.download).not.toHaveBeenCalled();
  expect(status).toBeNull();
});

it("downloads a completed request once and clears its status", async () => {
  mock.capture.mockResolvedValue({ arrayBuffer: async () => new Uint8Array(scenario.bytes).buffer });
  mock.download.mockResolvedValue(undefined);
  const statuses: (WorldPictureStatus | null)[] = [];
  const onStatus = (status: WorldPictureStatus | null) => { statuses.push(status); };
  const view = render(<WorldPictureRequest onStatus={onStatus} />);
  view.rerender(<WorldPictureRequest request={{ id: scenario.requestId }} onStatus={onStatus} />);
  await flushCapture();
  expect(mock.download).toHaveBeenCalledWith(scenario.filename, scenario.mime, new Uint8Array(scenario.bytes));
  expect(statuses.at(-1)).toBeNull();
  view.rerender(<WorldPictureRequest request={{ id: scenario.requestId }} onStatus={onStatus} />);
  expect(mock.capture).toHaveBeenCalledTimes(1);
});


it("does not start a download when canceled while reading the captured blob", async () => {
  let finish!: (bytes: ArrayBuffer) => void;
  mock.capture.mockResolvedValue({ arrayBuffer: () => new Promise<ArrayBuffer>((resolve) => { finish = resolve; }) });
  let status: WorldPictureStatus | null = null;
  const onStatus = (next: WorldPictureStatus | null) => { status = next; };
  const view = render(<WorldPictureRequest onStatus={onStatus} />);
  view.rerender(<WorldPictureRequest request={{ id: scenario.requestId }} onStatus={onStatus} />);
  await flushCapture();
  expect(finish).toBeTypeOf("function");
  act(() => (status as WorldPictureStatus | null)?.cancel());
  await act(async () => { finish(new Uint8Array(scenario.bytes).buffer); await Promise.resolve(); });
  expect(mock.download).not.toHaveBeenCalled();
});

it("keeps a dismissible error when saving fails", async () => {
  mock.capture.mockResolvedValue({ arrayBuffer: async () => new Uint8Array(scenario.bytes).buffer });
  mock.download.mockRejectedValue(new Error("save failed"));
  let status: WorldPictureStatus | null = null;
  const onStatus = (next: WorldPictureStatus | null) => { status = next; };
  const view = render(<WorldPictureRequest onStatus={onStatus} />);
  view.rerender(<WorldPictureRequest request={{ id: scenario.requestId }} onStatus={onStatus} />);
  await flushCapture();
  expect((status as WorldPictureStatus | null)?.error).toBe(true);
  act(() => (status as WorldPictureStatus | null)?.cancel());
  expect(status).toBeNull();
});
