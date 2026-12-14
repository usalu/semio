import { expect, test } from "bun:test";
import { join } from "node:path";

test("history data follows only the Products machine-state scope", async () => {
  const root = process.cwd();
  const { machinePathV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"));
  const priorDirectory = process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  const priorScope = process.env.SEMIO_MACHINE_STATE_SCOPE;
  try {
    delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
    delete process.env.SEMIO_MACHINE_STATE_SCOPE;
    expect(machinePathV1(root, ".cache", "b", "p", "m", "sourcing-data")).toBe(join(root, ".cache/b/p/m/sourcing-data"));
    process.env.SEMIO_MACHINE_STATE_DIRECTORY = join(root, ".cache", "scoped-test-root");
    process.env.SEMIO_MACHINE_STATE_SCOPE = "products";
    expect(machinePathV1(root, ".cache", "b", "p", "m", "sourcing-data")).toBe(join(root, ".cache/scoped-test-root/b/p/m/sourcing-data"));
    expect(machinePathV1(root, ".cache", "b", "r", "m")).toBe(join(root, ".cache/b/r/m"));
    const source = await Bun.file(join(import.meta.dir, "journey-history.ts")).text();
    expect(source.match(/join\(historyDataRoot,/g)).toHaveLength(4);
    expect(source).not.toContain(".cache/b/p/m/sourcing-data");
  } finally {
    if (priorDirectory === undefined) delete process.env.SEMIO_MACHINE_STATE_DIRECTORY; else process.env.SEMIO_MACHINE_STATE_DIRECTORY = priorDirectory;
    if (priorScope === undefined) delete process.env.SEMIO_MACHINE_STATE_SCOPE; else process.env.SEMIO_MACHINE_STATE_SCOPE = priorScope;
  }
});
