import assert from "node:assert/strict";
import { test } from "node:test";
import { Ctx } from "./lib.mjs";

test("unsupported backtrace diagnostics do not hide real browser failures", () => {
  const diagnostic = "[PROBE native.begin_close stage=Ready unsupported backtrace]";
  const logs = [
    { type: "error", text: `[worker] ${diagnostic}` },
    { type: "error", text: diagnostic },
    { type: "error", text: "Unsupported receiving decoder" },
    { type: "pageerror", text: diagnostic },
  ];
  const result = Ctx.prototype.consoleSince.call({ logs }, 0);
  assert.equal(result.fatal, 2);
  assert.deepEqual(result.fatalFirst, ["Unsupported receiving decoder", diagnostic]);
});
