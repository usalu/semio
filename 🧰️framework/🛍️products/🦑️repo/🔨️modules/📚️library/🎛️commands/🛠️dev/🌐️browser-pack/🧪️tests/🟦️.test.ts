import { expect, test } from "bun:test";
import { runNativeBrowserPackV1 } from "../🟦️.ts";

test("pack refuses unrelated authority and overlapping or outside directories", async () => {
  const run = (args: string[], original: string[] = ["repo", "dev", "browser-pack", ...args]) => runNativeBrowserPackV1(process.cwd(), { capabilities: { arguments: original } } as never, args);
  await expect(run(["draw", "source", "source/out"])).rejects.toThrow("Separate workspace");
  await expect(run(["draw", "source", "../outside"])).rejects.toThrow("Separate workspace");
  await expect(run(["draw", "source", "out"], ["repo", "dev", "browser-pack", "other", "source", "out"])).rejects.toThrow("Exact browser pack");
});

test("CAD raw pack rejects a different issued request and unsafe candidate paths", async () => {
  const argv = ["repo", "dev", "browser-pack", "cad", "source", "out", "--raw"];
  const run = (requested: string[], issued: string[]) =>
    runNativeBrowserPackV1(process.cwd(), { capabilities: { arguments: issued } } as never, requested);
  await expect(run(argv.slice(3), ["repo", "dev", "browser-pack", "bim", ...argv.slice(4)])).rejects.toThrow("Exact browser pack");
  await expect(run(argv.slice(3), [...argv.slice(0, 5), "another", "--raw"])).rejects.toThrow("Exact browser pack");
  for (const output of ["source/out", "../out"]) {
    const requested = ["cad", "source", output, "--raw"];
    await expect(run(requested, [...argv.slice(0, 3), ...requested])).rejects.toThrow("Separate workspace");
  }
});
