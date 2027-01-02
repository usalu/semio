import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

const vectors = await Bun.file(import.meta.dir + "/bim-schedule-place-owner.vectors.json").json();

test("Schedule Place owners match the SQLite lease oracle across window and target replacement", () => {
    const db = new Database(":memory:");
    try {
        db.exec(`
            CREATE TABLE live (
                window TEXT PRIMARY KEY, sheet TEXT, schedule TEXT, revision INTEGER,
                generation INTEGER, phase INTEGER DEFAULT 0
            );
            CREATE TABLE generations (generation INTEGER);
            INSERT INTO generations VALUES (0);
        `);
        const lookup = db.query("SELECT generation FROM live WHERE window=? AND sheet=? AND schedule=? AND revision=?");
        const next = db.query("UPDATE generations SET generation = generation + 1 RETURNING generation");
        const request = db.query("INSERT OR REPLACE INTO live (window,sheet,schedule,revision,generation) VALUES (?,?,?,?,?)");
        const claim = db.query("UPDATE live SET phase=1 WHERE window=? AND generation=? AND phase=0 RETURNING phase");
        const publish = db.query("UPDATE live SET phase=2 WHERE window=? AND generation=? AND phase=1 RETURNING phase");
        const cancel = db.query("DELETE FROM live WHERE window=?");
        const live = new Map<string, { key: string, generation: number, status: "queued" | "active" | "ready" }>();
        let generation = 0;
        for (const [action, window, ...args] of vectors.events) {
            switch (action) {
                case "request": {
                    const [sheet, schedule, revision, expected] = args;
                    const key = JSON.stringify([sheet, schedule, revision]);
                    if (live.get(window)?.key !== key) live.set(window, { key, generation: ++generation, status: "queued" });
                    const current = lookup.get(window, sheet, schedule, revision) as { generation: number } | null;
                    const lease = current ?? next.get() as { generation: number };
                    if (!current) request.run(window, sheet, schedule, revision, lease.generation);
                    expect(live.get(window)?.generation).toBe(expected);
                    expect(lease.generation).toBe(expected);
                    break;
                }
                case "claim":
                case "publish": {
                    const [token, expected] = args;
                    const lease = live.get(window);
                    const accepted = lease?.generation === token && lease?.status === (action === "claim" ? "queued" : "active");
                    if (accepted && lease) lease.status = action === "claim" ? "active" : "ready";
                    const result = (action === "claim" ? claim : publish).get(window, token);
                    expect(accepted, action + " " + window + " " + token).toBe(expected);
                    expect(result !== null, action + " " + window + " " + token + " SQLite").toBe(expected);
                    break;
                }
                case "cancel":
                    live.delete(window);
                    cancel.run(window);
                    break;
                default:
                    throw Error("Unknown lease event " + action);
            }
        }
    } finally {
        db.close();
    }
});
