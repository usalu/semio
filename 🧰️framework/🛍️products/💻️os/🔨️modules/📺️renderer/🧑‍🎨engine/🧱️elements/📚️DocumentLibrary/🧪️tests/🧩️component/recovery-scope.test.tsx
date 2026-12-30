import * as React from "../../../⚛️react-port/🟦️.ts";
import { act, cleanup, fireEvent, render, screen } from "@semio-tech/ui-react/test";
import { DatabaseSync } from "node:sqlite";
import { afterEach, expect, it } from "vitest";
import { StoredRecoveryScopeV1, useStoredBackupNoticeV1 } from "../../🪝️shell/💾️backup-notice/🟦️.tsx";
import cases from "../🧫️fixtures/recovery-scope.json";
afterEach(cleanup);
it.each(cases)("isolates a previous-document lookup resolved $oldLookup a document switch", async ({ oldLookup }) => {
  const old = Promise.withResolvers<number | undefined>(), backup = Promise.withResolvers<boolean>();
  function Panel({ id }: { id: string }) {
    const [opened, setOpened] = React.useState<number>();
    const { notice, save } = useStoredBackupNoticeV1();
    React.useEffect(() => { void (id === "a" ? old.promise : Promise.resolve(undefined)).then(setOpened); }, [id]);
    return <><p role="status">{notice ?? "stalled"}</p>{opened === undefined ? null : <span>Opened {opened}</span>}<button onClick={() => void save(() => backup.promise)}>Save</button></>;
  }
  const view = (id: string) => <StoredRecoveryScopeV1 id={id}><Panel id={id} /></StoredRecoveryScopeV1>;
  const mounted = render(view("a"));
  fireEvent.click(screen.getByRole("button", { name: "Save" }));
  if (oldLookup === "before") await act(async () => old.resolve(123));
  mounted.rerender(view("b"));
  await act(async () => { if (oldLookup === "after") old.resolve(123); backup.resolve(false); });
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select ? = ? as visible").get("a", "b") as { visible: number };
  expect(Boolean(oracle.visible)).toBe(false);
  expect(screen.queryByText("Opened 123")).toBeNull();
  expect(screen.getByRole("status").textContent).toBe("stalled");
});
