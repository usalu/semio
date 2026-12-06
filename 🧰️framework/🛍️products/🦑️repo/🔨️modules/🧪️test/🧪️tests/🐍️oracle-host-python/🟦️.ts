/** 🐍️ Test platform: the oracle host interpreter law
 *
 * A checkout that declares a locked Python environment never silently falls back to the system python3.
 */

//#region 🔌️Adapters
import { describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { oracleHostPython } from "../../🖥️host/🏗️materialization/🟦️.ts";
import { pythonEnvironmentInterpreterV1, pythonEnvironmentOfProjectV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts";
//#endregion 🔌️Adapters

//#region 🧪️Tests
describe("🐍️ oracle host interpreter", () => {
  test("the oracle host interpreter is the synchronized locked environment, never a silent system python3 fallback", () => {
    const saved = process.env.SEMIO_PYTHON;
    delete process.env.SEMIO_PYTHON;
    const workspace = mkdtempSync(join(tmpdir(), "semio-oracle-host-python-"));
    try {
      expect(oracleHostPython(workspace)).toBe("python3");
      writeFileSync(join(workspace, "pyproject.toml"), "[project]\nname = \"a\"\n");
      expect(oracleHostPython(workspace)).toBe("python3");
      writeFileSync(join(workspace, "uv.lock"), "version = 1\n");
      expect(() => oracleHostPython(workspace)).toThrow(/repo dependencies ensure/);
      const interpreter = pythonEnvironmentInterpreterV1(pythonEnvironmentOfProjectV1(workspace, "workspace"));
      mkdirSync(dirname(interpreter), { recursive: true });
      writeFileSync(interpreter, "");
      expect(oracleHostPython(workspace)).toBe(interpreter);
      writeFileSync(join(workspace, "uv.lock"), "version = 2\n");
      expect(() => oracleHostPython(workspace)).toThrow(/not synchronized/);
      const nested = join(workspace, "sub");
      mkdirSync(nested);
      expect(oracleHostPython(nested), "the lookup is bounded by the given root and never walks to a parent's lock").toBe("python3");
      process.env.SEMIO_PYTHON = "explicit-python";
      expect(oracleHostPython(workspace)).toBe("explicit-python");
    } finally {
      if (saved === undefined) delete process.env.SEMIO_PYTHON; else process.env.SEMIO_PYTHON = saved;
      rmSync(workspace, { recursive: true, force: true });
    }
  });
});
//#endregion 🧪️Tests
