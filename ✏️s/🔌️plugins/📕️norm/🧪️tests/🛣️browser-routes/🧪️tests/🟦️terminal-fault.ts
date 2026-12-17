import { expect, test } from "bun:test";
import { EventEmitter } from "node:events";
import rows from "../🧫️fixtures/🔣️terminal-fault.json" with { type: "json" };
import { RouteTerminalFaultV1, terminalActorFaultV1, watchRouteV1 } from "../🏃️driver/🟦️.ts";

test("route terminal fault vectors preserve other-route and recoverable diagnostics", () => {
  for (const row of rows) expect(terminalActorFaultV1(row.text, row.route), row.id).toBe(row.terminal);
});

test("matching stopped actor interrupts a pending wait and retains the fault", async () => {
  const page = new EventEmitter();
  const watch = watchRouteV1(page as never, "https://example.test", "iso16757");
  const pending = new Promise<never>(() => {});
  const raced = watch.wait(pending);
  const text = rows[0]!.text;
  page.emit("console", { type: () => "error", text: () => text });
  await expect(raced).rejects.toBeInstanceOf(RouteTerminalFaultV1);
  expect([...watch.faults]).toEqual([text.slice(0, 500)]);
});

test("recoverable and foreign faults do not interrupt a successful wait", async () => {
  const page = new EventEmitter();
  const watch = watchRouteV1(page as never, "https://example.test", "din4108");
  page.emit("console", { type: () => "error", text: () => rows[0]!.text });
  expect(await watch.wait(Promise.resolve("ready"))).toBe("ready");
  expect(watch.faults.size).toBe(1);
});
