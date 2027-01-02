import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
const dir = join(import.meta.dirname, "🗑️generated/bim-mount-roster-wire-stage");
test("strict roster wire responses preserve the exact activation and transition", async () => {
  const review = JSON.parse(await readFile(join(dir, "review.json"), "utf8"));
  const row = review.changes.find((row: { path: string }) => row.path.endsWith("🪟️mount/🟦️.ts"));
  const wire = await import(join(dir, row.after));
  const request = { kind: "browser-actor-mount-transition", scope: { spaceId: "s", documentId: "d" }, clientInstanceId: "c", activationGeneration: "2", transition: { session: "session", sequence: 1, type: "mount", windowId: "w", kind: "k", incarnation: "i" } };
  for (const outcome of ["roster-not-ready", "owner-invalid"]) {
    const response = { ...request, kind: "browser-actor-mount-transition-rejected", outcome };
    expect(wire.parseMountRejectionV1(response)).toEqual(response);
    expect(() => wire.parseMountRejectionV1({ ...response, extra: true })).toThrow();
  }
  expect(() => wire.parseMountRejectionV1({ ...request, kind: "browser-actor-mount-transition-rejected", outcome: "ready" })).toThrow();
  expect(() => wire.parseMountRejectionV1({ ...request, kind: "browser-actor-mount-transition-rejected", outcome: "roster-not-ready", transition: { ...request.transition, sequence: 0 } })).toThrow();
});
test("disabled route only emits typed failures for the still-current reservation", async () => {
  const review = JSON.parse(await readFile(join(dir, "review.json"), "utf8"));
  const row = review.changes.find((row: { path: string }) => row.path.endsWith("🏪️store/👷️worker/🟦️.ts"));
  const source = await readFile(join(dir, row.after), "utf8");
  expect(source).toContain("if (!MOUNT_AUTHORITY_ENABLED) break;");
  expect(source).toContain("current.browserActorReservation === reservation");
  expect(source).toContain('error instanceof MountAdmissionError && error.admission !== "kind-invalid"');
  expect(source).toContain('outcome: error.admission === "roster-not-ready" ? "roster-not-ready" : "owner-invalid"');
});
