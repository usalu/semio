import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";

const generated = new URL("./🗑️generated/", import.meta.url);

async function receiverModule() {
  const dir = new URL("bim-pane-mount-snapshot-cache-stage/", generated);
  const bytes = readFileSync(new URL("review.json", dir));
  expect(Bun.SHA256.hash(bytes, "hex")).toBe("5774c375fea590d9273d2f925bf4936337f1eb2fa451f724be0fd374a738848b");
  const [row] = JSON.parse(bytes.toString()).changes;
  const source = readFileSync(new URL(row.after, dir));
  expect(Bun.SHA256.hash(source, "hex")).toBe(row.after);
  const root = JSON.parse(readFileSync(new URL("bim-candidate-source-1625.json", generated), "utf8")).root;
  const dep = pathToFileURL(root + "/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
  const patched = source.toString().replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts", dep);
  return import("data:text/javascript;base64," +
    Buffer.from(new Bun.Transpiler({ loader: "ts" }).transformSync(patched)).toString("base64"));
}
const mount = (windowId: string, sequence = 1, incarnation = "first") =>
  ({ session: "s", sequence, type: "mount", windowId, kind: "outline", incarnation });
const close = (opened: ReturnType<typeof mount>) => ({ ...opened, type: "close", sequence: opened.sequence + 1 });

test("stable mounted snapshot does not revisit historical windows or clone mount records", async () => {
  const { MountReceiver } = await receiverModule();
  const receiver = new MountReceiver("s", async () => {});
  for (let i = 0; i < 2048; i++) {
    const opened = mount("closed-" + i);
    await receiver.receive(opened);
    await receiver.receive(close(opened));
  }
  const plan = await receiver.receive(mount("plan"));
  const before = receiver.snapshotCurrent();
  expect(before).toEqual([plan]);
  expect(before[0]).toBe(plan);
  expect(Object.isFrozen(before)).toBe(true);
  expect(Object.isFrozen(before[0])).toBe(true);
  const windows = receiver.windows as Map<string, unknown>;
  windows.values = () => { throw Error("Unexpected historical window scan"); };
  for (let i = 0; i < 256; i++) {
    expect(receiver.snapshotCurrent()).toBe(before);
  }
  expect(receiver.paint(plan, 1)).toBe(true);
  expect(receiver.snapshotCurrent()).toBe(before);
  await expect(receiver.receive({ ...plan, sequence: 2 })).rejects.toThrow("Window already mounted");
  expect(receiver.snapshotCurrent()).toBe(before);
});

test("pending activation and revoked close invalidate earlier snapshots before callback work", async () => {
  const { MountReceiver } = await receiverModule();
  let activate!: () => void;
  let settle!: () => void;
  const receiver = new MountReceiver("s", () => new Promise<void>(resolve => { settle = resolve; }), 4096,
    () => new Promise<void>(resolve => { activate = resolve; }));
  const empty = receiver.snapshotCurrent();
  expect(empty).toBe(receiver.snapshotCurrent());
  const first = mount("plan");
  const opening = receiver.receive(first);
  expect(() => receiver.snapshotCurrent()).toThrow("Mount transition pending");
  await Promise.resolve();
  activate();
  await opening;
  const live = receiver.snapshotCurrent();
  expect(live).toEqual([first]);
  const closing = receiver.receive(close(first));
  expect(() => receiver.snapshotCurrent()).toThrow("Mount transition pending");
  await Promise.resolve();
  settle();
  await closing;
  const nextEmpty = receiver.snapshotCurrent();
  expect(nextEmpty).toEqual([]);
  expect(nextEmpty).not.toBe(live);
  const second = mount("plan", 3, "second");
  const reopening = receiver.receive(second);
  expect(() => receiver.snapshotCurrent()).toThrow("Mount transition pending");
  await Promise.resolve();
  activate();
  await reopening;
  expect(receiver.snapshotCurrent()).toEqual([second]);
  expect(live).toEqual([first]);
});

test("cached output agrees with SQLite after multiple independent window transitions", async () => {
  const { MountReceiver } = await receiverModule();
  const receiver = new MountReceiver("s", async () => {});
  using db = new Database(":memory:");
  db.exec("CREATE TABLE active(id TEXT PRIMARY KEY, incarnation TEXT NOT NULL)");
  const plan = mount("plan"), section = mount("section"), nextPlan = mount("plan", 3, "second");
  for (const event of [plan, section, close(plan), nextPlan, close(section)]) {
    await receiver.receive(event);
    if (event.type === "mount") db.query("INSERT INTO active VALUES (?, ?)").run(event.windowId, event.incarnation);
    else db.query("DELETE FROM active WHERE id = ?").run(event.windowId);
    const snapshot = receiver.snapshotCurrent();
    expect(snapshot.map(row => ({ id: row.windowId, incarnation: row.incarnation })).sort((a, b) => a.id.localeCompare(b.id)))
      .toEqual(db.query("SELECT * FROM active ORDER BY id").all());
    expect(receiver.snapshotCurrent()).toBe(snapshot);
  }
});

test("failed settlement cannot expose a cached live mount before its exact retry", async () => {
  const { MountReceiver } = await receiverModule();
  let attempts = 0;
  const receiver = new MountReceiver("s", async () => {
    attempts++;
    if (attempts === 1) throw Error("renderer close refused");
  });
  const first = mount("plan");
  await receiver.receive(first);
  const live = receiver.snapshotCurrent();
  await expect(receiver.receive(close(first))).rejects.toThrow("renderer close refused");
  expect(receiver.current("plan")).toBeNull();
  expect(() => receiver.snapshotCurrent()).toThrow("Mount transition pending");
  await expect(receiver.receive(mount("plan", 3, "second"))).rejects.toThrow("Mount transition pending");
  await receiver.receive(close(first));
  expect(receiver.snapshotCurrent()).toEqual([]);
  expect(attempts).toBe(2);
  expect(live).toEqual([first]);
});
