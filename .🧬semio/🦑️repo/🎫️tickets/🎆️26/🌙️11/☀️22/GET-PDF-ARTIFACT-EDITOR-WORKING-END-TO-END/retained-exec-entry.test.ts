import { expect, test } from "bun:test";
import { fileURLToPath } from "node:url";
import { heldRuntimeExecRequestV1, withHeldRuntimeExecBootstrapV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts";

test("retained exec selects an actual command and refuses a missing receipt", async () => {
  const args = ["repo", "--tool=semio", "exec", "--projects=os-hub", "--", "repo", "probe.ts"];
  expect(await heldRuntimeExecRequestV1(args, {})).toBe(true);
  expect(await heldRuntimeExecRequestV1(["repo", "exec", "--projects=os-hub"], {})).toBe(false);
  await expect(withHeldRuntimeExecBootstrapV1("/nonexistent-retained-runtime", args, new AbortController().signal, {}, async () => {})).rejects.toThrow();
});

test("root help works and an unparented child cannot enter", async () => {
  const root = fileURLToPath(new URL("../../../../../../../📜️script.ts", import.meta.url));
  const run = async (args: string[]) => {
    const child = Bun.spawn([process.execPath, root, ...args], { stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const [stdout, stderr, status] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
    return { stdout, stderr, status };
  };
  const help = await run(["--help"]);
  expect(help.status).toBe(0);
  expect(help.stdout.length).toBeGreaterThan(0);
  const child = await run(["--held-runtime-bootstrap-v1", "repo", "exec", "--projects=os-hub", "--", "repo", "probe.ts"]);
  expect(child.status).not.toBe(0);
  expect(child.stderr).toContain("Held runtime parent channel closed");
});
