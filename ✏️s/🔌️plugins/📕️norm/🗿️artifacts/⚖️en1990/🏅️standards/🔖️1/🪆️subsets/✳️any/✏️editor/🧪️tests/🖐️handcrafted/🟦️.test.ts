/** 🧮️ The Python oracle derives the same row identities the fixture pins for the Rust windows.
 * @see ./🐍️rows-oracle.py */
import { expect, test } from "bun:test";
import { join } from "node:path";
import { runToolV1 } from "@semio-tech/process/tools/run";
import fixture from "./🔣️.json" with { type: "json" };

const program = "import io,runpy,sys; sys.stdin=io.StringIO(sys.argv[2]); runpy.run_path(sys.argv[1],run_name='__main__')";

for (const row of [...fixture.matrixRows, ...fixture.longLists])
  test(`rows of ${row.case}`, async () => {
    const result = await runToolV1("python", ["-I", "-B", "-c", program, join(import.meta.dir, "🐍️rows-oracle.py"), JSON.stringify(row.input)], {
      cwd: import.meta.dir,
      capture: true,
      check: false,
      overrides: { PYTHONUTF8: "1", PYTHONDONTWRITEBYTECODE: "1" },
    });
    expect(JSON.parse(result.stdout)).toEqual(row.sections);
  });
