import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const root = new URL("./🗑️generated/bim-mount-roster-stage/", import.meta.url);
const review = JSON.parse(readFileSync(new URL("review.json", root), "utf8"));
const source = (suffix: string) => {
  const change = review.changes.find((row: { path: string }) => row.path.endsWith(suffix));
  expect(change).toBeDefined();
  return readFileSync(new URL(change.after, root), "utf8");
};

test("actual staged authority distinguishes stale roster from a retired owner", async () => {
  const wire = source("🪟️mount/🟦️.ts");
  const js = new Bun.Transpiler({ loader: "ts", target: "bun" }).transformSync(wire);
  const api = await import("data:text/javascript;base64," + Buffer.from(js).toString("base64"));
  const admission = { currentOwner: true, type: "mount", windowId: "pane", kind: "plan", windows: new Map(), kinds: new Set(["plan"]) };
  expect(api.mountAdmission(admission)).toBe("roster-not-ready");
  admission.windows.set("pane", "old");
  expect(api.mountAdmission(admission)).toBe("roster-not-ready");
  admission.windows.set("pane", "plan");
  expect(api.mountAdmission(admission)).toBe("ready");
  expect(api.mountAdmission({ ...admission, currentOwner: false })).toBe("owner-retired");
  expect(api.mountAdmission({ ...admission, kind: "unknown" })).toBe("kind-invalid");
  expect(api.mountAdmission({ ...admission, type: "close", windows: new Map() })).toBe("ready");
  expect(api.mountAdmission({ ...admission, currentOwner: false, type: "close" })).toBe("owner-retired");
});

test("reservation performs admission before binding a receiver", () => {
  const state = source("🧷️actor-reservation/🗃️state/🟦️.ts");
  expect(state).toContain("throw new MountAdmissionError(admission)");
  expect(state.indexOf("throw new MountAdmissionError(admission)")).toBeLessThan(state.indexOf("this.mountReceiver = new MountReceiver"));
  expect(state).toContain("this.observedWindows");
  expect(state).toContain("this.windowKeys");
  expect(source("🏪️store/👷️worker/🟦️.ts")).toContain("const MOUNT_AUTHORITY_ENABLED = false;");
});
