/** 🧰️ Checks the detached plugin handle's handoff to registry publication. */
import { beforeEach, expect, it, vi } from "vitest";
import type { PluginSource } from "@semio-tech/framework";
import { captureStagedPluginReplacementBatchV1, stagePluginReplacementV1 } from "../../🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/staged-replacement.ts";

const port = vi.hoisted(() => ({ prepare: vi.fn(), capture: vi.fn() }));
vi.mock("../../🧱️elements/🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx", () => ({ preparePluginModuleResilient: port.prepare }));
vi.mock("../../🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts", () => ({ capturePreparedPluginModuleBatchV1: port.capture }));

beforeEach(() => vi.resetAllMocks());

const source = { acquireModule: vi.fn(async () => ({ moduleUrl: "module", rebuiltAt: 1 })) } as unknown as PluginSource;
function candidate() {
  return { handle: { dispose: vi.fn(async () => {}) }, publish: vi.fn() };
}

it("disposes a prepared replacement when acquisition ends after cancellation", async () => {
  const abort = new AbortController();
  const prepared = candidate();
  port.prepare.mockImplementationOnce(async () => { abort.abort(); return prepared; });
  await expect(stagePluginReplacementV1(source, "trinity", undefined, abort.signal)).rejects.toMatchObject({ name: "AbortError" });
  expect(prepared.handle.dispose).toHaveBeenCalledTimes(1);
  expect(prepared.publish).not.toHaveBeenCalled();
});

it("transfers both staged handles to the single captured registry publication", async () => {
  const prepared = [candidate(), candidate()];
  const publish = vi.fn();
  port.prepare.mockResolvedValueOnce(prepared[0]).mockResolvedValueOnce(prepared[1]);
  port.capture.mockReturnValueOnce({ publish });
  const { signal } = new AbortController();
  const stages = await Promise.all(["trinity", "flow"].map(id => stagePluginReplacementV1(source, id, undefined, signal)));
  const predecessors = [undefined, undefined];
  const batch = captureStagedPluginReplacementBatchV1(stages, predecessors);
  expect(port.capture).toHaveBeenCalledExactlyOnceWith(prepared, predecessors);
  batch.publish();
  expect(publish).toHaveBeenCalledTimes(1);
  expect(() => batch.publish()).toThrow("plugin-replacement.not-staged");
  await Promise.all(stages.map(stage => stage.dispose()));
  for (const module of prepared) {
    expect(module.handle.dispose).not.toHaveBeenCalled();
    expect(module.publish).not.toHaveBeenCalled();
  }
});
