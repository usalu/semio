/** 🧪️ Correlates one visible transfer task to actual archive load statuses. */
import { cleanup, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { documentTransferTasksV1, TaskManagerTasksPanel } from "../../🧱️elements/🧵️TaskManager/🟦️.tsx";
import fixture from "./🔣️.json";

afterEach(cleanup);
it("preserves task identity and guest status without archive payload", () => {
  const controls = { onCancel: vi.fn(), onSuspend: vi.fn(), onResume: vi.fn() };
  const task = (state: "running" | "cancelled") => documentTransferTasksV1([{ id: "transfer-a", file: "archive.semio-archive", pluginId: "cad", startedAtMs: 1, progress: { completed: 3, total: 9, text: "3/9" }, cancelling: state === "cancelled", archiveLoad: { instanceId: fixture.instanceId, operation: fixture.operation, state } }]);
  const view = render(<TaskManagerTasksPanel tasks={task("running")} controls={controls} />);
  const row = () => view.container.querySelector('[data-semio-task-manager-task="documentTransfer:transfer-a"]');
  expect(row()?.getAttribute("data-semio-document-load-instance")).toBe(String(fixture.instanceId));
  expect(row()?.getAttribute("data-semio-document-load-operation")).toBe(String(fixture.operation));
  expect(row()?.getAttribute("data-semio-document-load-state")).toBe(fixture.states[0]);
  view.rerender(<TaskManagerTasksPanel tasks={task("cancelled")} controls={controls} />);
  expect(row()?.getAttribute("data-semio-document-load-operation")).toBe(String(fixture.operation));
  expect(row()?.getAttribute("data-semio-document-load-state")).toBe(fixture.states[1]);
  expect(row()?.outerHTML).not.toContain("parent_pack");
});
