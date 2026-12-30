import { act, cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import { DatabaseSync } from "node:sqlite";
import { afterEach, expect, it } from "vitest";
import { documentsForShellV1 } from "../../🪝️shell/🟦️.tsx";
import { useStoredBackupNoticeV1 } from "../../🪝️shell/💾️backup-notice/🟦️.tsx";
import cases from "../🧫️fixtures/stored-backup-notice.json";
afterEach(cleanup);
it.each(cases)("updates the recovery notice from the latest stored backup: $results", async ({ results, notice }) => {
  expect(documentsForShellV1).toBeTypeOf("function");
  let next = 0;
  function View() {
    const state = useStoredBackupNoticeV1();
    return <><p role="status">{state.notice ?? "stalled"}</p><button onClick={() => void state.save(async () => results[next++]!)}>Save</button></>;
  }
  render(<View />);
  await act(async () => { fireEvent.click(screen.getByRole("button", { name: "Save" })); });
  expect(screen.getByRole("status").textContent).toBe("savedWithoutImages");
  await act(async () => { fireEvent.click(screen.getByRole("button", { name: "Save" })); });
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select case when ? then 'stalled' else 'savedWithoutImages' end as notice").get(Number(results.at(-1))) as { notice: string };
  expect(oracle.notice).toBe(notice);
  expect(screen.getByRole("status").textContent).toBe(notice);
});
