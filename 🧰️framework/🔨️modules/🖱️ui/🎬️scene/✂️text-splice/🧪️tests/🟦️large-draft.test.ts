import { test } from "bun:test";
import { fileURLToPath } from "node:url";

test("large draft replacement retains exact Unicode scalar changes on V8", async () => {
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "node", "--", fileURLToPath(new URL("./🟦️large-draft-v8.ts", import.meta.url))], { stdout: "pipe", stderr: "pipe" });
  const [code, stdout, stderr] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
  if (code !== 0 || !stdout.includes("large draft V8 witness passed")) throw new Error(`V8 witness failed (${code}): ${stdout} ${stderr}`);
}, 30_000);
