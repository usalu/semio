import { act, cleanup, fireEvent, render, screen, waitFor } from "@semio-tech/ui-react/test";
import { DatabaseSync } from "node:sqlite";
import { afterEach, expect, it, vi } from "vitest";
import { useStoredBackupNoticeV1 } from "../../🪝️shell/💾️backup-notice/🟦️.tsx";
import cases from "../🧫️fixtures/backup-single-flight.json";
afterEach(cleanup);
it.each(cases)("allows one pending backup and permits retry after $outcome", async ({ outcome, firstStarts }) => {
  const pending = Promise.withResolvers<boolean>();
  const work = vi.fn().mockImplementationOnce(() => pending.promise).mockResolvedValue(true);
  function View() {
    const { save, saving, notice, setNotice } = useStoredBackupNoticeV1();
    return <><p role="status">{notice ?? "ready"}</p><button disabled={saving} onClick={() => void save(work).catch(() => setNotice("unreadableStored"))}>Save</button></>;
  }
  render(<View />);
  const button = screen.getByRole("button", { name: "Save" }) as HTMLButtonElement;
  act(() => { fireEvent.click(button); fireEvent.click(button); });
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select min(?, 1) as starts").get(2) as { starts: number };
  expect(oracle.starts).toBe(firstStarts);
  expect(work).toHaveBeenCalledTimes(firstStarts);
  expect(button.disabled).toBe(true);
  await act(async () => { if (outcome === "success") pending.resolve(false); else pending.reject(new Error("unreadable")); });
  await waitFor(() => expect(button.disabled).toBe(false));
  expect(screen.getByRole("status").textContent).toBe(outcome === "success" ? "savedWithoutImages" : "unreadableStored");
  await act(async () => { fireEvent.click(button); });
  expect(work).toHaveBeenCalledTimes(2);
  expect(screen.getByRole("status").textContent).toBe("ready");
});
