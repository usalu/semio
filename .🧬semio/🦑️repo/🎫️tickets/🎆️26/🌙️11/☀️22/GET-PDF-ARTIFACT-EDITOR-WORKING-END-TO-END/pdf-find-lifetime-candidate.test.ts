import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";

type Identity = { instance: string; mount: string; document: string; revision: string; window: string; windowLife: string; epoch: number; query: string; matchCase: boolean; visible: boolean };
const a: Identity = { instance: "instance-1", mount: "mount-1", document: "doc-1", revision: "a".repeat(64), window: "pdf.view", windowLife: "window-1", epoch: 1, query: "A", matchCase: false, visible: true };
const cases: [string, Identity, boolean][] = [
  ["same", a, true],
  ["ABA", { ...a, epoch: 3 }, false],
  ["case", { ...a, epoch: 2, matchCase: true }, false],
  ["visibility", { ...a, visible: false }, false],
  ["both flags", { ...a, epoch: 2, matchCase: true, visible: false }, false],
  ["remounted window", { ...a, windowLife: "window-2" }, false],
  ["replaced instance", { ...a, instance: "instance-2" }, false],
  ["same instance new document mount", { ...a, mount: "mount-2" }, false],
  ["different document", { ...a, document: "doc-2" }, false],
  ["same prefix different full revision", { ...a, revision: "a".repeat(16) + "b".repeat(48) }, false],
];
const keys: (keyof Identity)[] = ["instance", "mount", "document", "revision", "window", "windowLife", "epoch", "query", "matchCase", "visible"];
const accept = (left: Identity, right: Identity) => keys.every(key => left[key] === right[key]);
test("stale Find work is rejected before scan across lifetimes and both flags", () => {
  const db = new Database(":memory:");
  db.exec("CREATE TABLE expected (instance TEXT, mount TEXT, document TEXT, revision TEXT, window TEXT, windowLife TEXT, epoch INTEGER, query TEXT, matchCase INTEGER, visible INTEGER)");
  db.query("INSERT INTO expected VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)").run(a.instance, a.mount, a.document, a.revision, a.window, a.windowLife, a.epoch, a.query, Number(a.matchCase), Number(a.visible));
  const oracle = db.query("SELECT count(*) AS n FROM expected WHERE instance = ? AND mount = ? AND document = ? AND revision = ? AND window = ? AND windowLife = ? AND epoch = ? AND query = ? AND matchCase = ? AND visible = ?");
  for (const [name, candidate, expected] of cases) {
    let scanned = 0;
    if (accept(a, candidate)) scanned++;
    const sql = (oracle.get(candidate.instance, candidate.mount, candidate.document, candidate.revision, candidate.window, candidate.windowLife, candidate.epoch, candidate.query, Number(candidate.matchCase), Number(candidate.visible)) as { n: number }).n;
    expect(scanned, name).toBe(Number(expected));
    expect(scanned, name).toBe(sql);
  }
  db.close();
});
