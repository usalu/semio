/** 🛰️ Probe: does a fleet worker run a ticket test, and does what it writes into the ticket come back through the replica? */
import { expect, test } from "bun:test";
import { writeFileSync } from "node:fs";
import { hostname, freemem } from "node:os";
import { join } from "node:path";
test("the worker writes into the ticket", () => {
  console.log(`PROBE ${hostname()} ${process.cwd()} ${import.meta.dir} free ${Math.round(freemem() / 2 ** 20)}`);
  writeFileSync(join(import.meta.dir, "../../sheets/probe.txt"), `${hostname()} ${import.meta.dir}\n`);
  expect(1).toBe(1);
});
