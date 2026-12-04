import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./retirement-proof.json";
import { predecessorPageInstance, retiredPredecessor, type TimelineSample } from "./retirement-proof.ts";

test("predecessor proof matches the neutral cases and independent SQLite", () => {
  const samples = fixture.samples as Record<string, TimelineSample>;
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE events (position INTEGER, name TEXT, time REAL, plugin, instance, surface)");
    for (const row of fixture.cases) {
      const installs = row.installs.map(key => samples[key]!);
      const marks = row.marks.map(key => samples[key]!);
      const instance = predecessorPageInstance(installs);
      const witness = instance === undefined ? undefined : retiredPredecessor(marks, instance, row.checkpoint);
      expect([instance ?? null, witness?.started.startTime ?? null, witness?.completed.startTime ?? null], row.id).toEqual(row.expected);
      db.run("DELETE FROM events");
      for (const [position, sample] of [...installs, ...marks].entries()) {
        const detail = sample.detail as { pluginId?: string; instanceId?: number | string; surfaceId?: string } | null | undefined;
        db.run("INSERT INTO events VALUES (?, ?, ?, ?, ?, ?)", position, sample.name, sample.startTime, detail?.pluginId ?? null, detail?.instanceId ?? null, detail?.surfaceId ?? null);
      }
      const selected = db.query("SELECT instance FROM events WHERE name = ? AND typeof(instance) = 'integer' AND surface = CAST(instance AS TEXT) || ':pdf.page' ORDER BY position DESC LIMIT 1").get("semio.hop.patch.install") as { instance: number } | null;
      const start = selected && db.query("SELECT time FROM events WHERE name = ? AND plugin = ? AND instance = ? AND time >= ? ORDER BY position LIMIT 1").get("semio.session.predecessor.retiring", "stdio-pdf", selected.instance, row.checkpoint) as { time: number } | null;
      const done = start && db.query("SELECT time FROM events WHERE name = ? AND plugin = ? AND instance = ? AND time >= ? AND time >= ? ORDER BY position LIMIT 1").get("semio.instance.lifecycle.retired", "stdio-pdf", selected!.instance, row.checkpoint, start.time) as { time: number } | null;
      expect([selected?.instance ?? null, done ? start!.time : null, done?.time ?? null], row.id).toEqual(row.expected);
    }
  } finally { db.close(); }
});
