import { expect, test } from "bun:test";
import { OWNED_FAILURE_TAIL_LIMIT, OwnedCommandFailure } from "../../🟦️.ts";
import { preparationDiagnosticV1 } from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🩺️diagnostic/🟦️.ts";
import * as owned from "../../../🟦️.ts";

test("a failed owned child carries the bounded tail of its stderr", async () => {
  const code = 'console.error("noise ".repeat(5000));console.error("RECIPE-CAUSE missing input");process.exit(3)';
  const failure = await owned.runOwnedCommand("node", ["--eval", code], process.cwd(), "tail-carrier", 15000, { stdout: "stderr", onLine: () => {} }).then(() => undefined, error => error);
  expect(failure).toBeInstanceOf(OwnedCommandFailure);
  expect(failure.outcome).toEqual({ version: 1, status: 3, signal: null });
  expect(failure.tail).toContain("RECIPE-CAUSE missing input");
  expect(failure.tail.length).toBeLessThanOrEqual(OWNED_FAILURE_TAIL_LIMIT);
});

test("the tail stays out of the outcome and is absent when the child said nothing", () => {
  const silent = new OwnedCommandFailure("quiet", { version: 1, status: 1, signal: null });
  expect(silent.tail).toBeUndefined();
  expect(silent.message).toBe("quiet failed (1)");
  expect(Object.keys(silent.outcome)).toEqual(["version", "status", "signal"]);
});

test("the child cause survives the bounded preparation diagnostic", () => {
  const failure = new OwnedCommandFailure("cargo:owner-preparation", { version: 1, status: 1, signal: null }, "x\n".repeat(4000) + "RECIPE-CAUSE missing input");
  const wire = "setup\n".repeat(900) + `${failure.stack}\n${JSON.stringify(failure.tail)}\n` + "teardown\n".repeat(900);
  expect(preparationDiagnosticV1(wire)).toContain("RECIPE-CAUSE missing input");
});
