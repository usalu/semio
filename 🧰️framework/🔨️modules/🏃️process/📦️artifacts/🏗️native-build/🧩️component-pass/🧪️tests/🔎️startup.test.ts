import { expect, test } from "bun:test";
import startup from "./🔎️startup.json" with { type: "json" };
import { withNativeBuildStartupPhaseV1 } from "../📣️diagnostic.ts";

for (const row of startup) {
  test("native startup reports " + row.phase + " while its effect is held", async () => {
    const lines: string[] = [];
    const failure = new Error("phase stopped");
    const result = Object.freeze({ phase: row.phase });
    let finish!: () => void;
    const held = new Promise<void>(resolve => { finish = resolve; });
    const running = withNativeBuildStartupPhaseV1(line => lines.push(line), row.phase, async () => {
      await held;
      if (row.outcome === "stopped") throw failure;
      return result;
    });

    try {
      expect(lines).toEqual(row.whileHeld);
    } finally {
      finish();
    }
    if (row.outcome === "stopped") await expect(running).rejects.toBe(failure);
    else expect(await running).toBe(result);
    expect(lines).toEqual(row.after);
  });
}
