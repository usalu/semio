import { expect, test } from "bun:test";
import { runNativeBrowserPackV1 } from "../🟦️.ts";

test("pack refuses unrelated authority and overlapping or outside directories", async () => {
  const run = (args: string[], original: string[] = ["repo", "dev", "browser-pack", ...args]) => runNativeBrowserPackV1(process.cwd(), { capabilities: { arguments: original } } as never, args);
  await expect(run(["draw", "source", "source/out"])).rejects.toThrow("Separate workspace");
  await expect(run(["draw", "source", "../outside"])).rejects.toThrow("Separate workspace");
  await expect(run(["draw", "source", "out"], ["repo", "dev", "browser-pack", "other", "source", "out"])).rejects.toThrow("Exact browser pack");
});
