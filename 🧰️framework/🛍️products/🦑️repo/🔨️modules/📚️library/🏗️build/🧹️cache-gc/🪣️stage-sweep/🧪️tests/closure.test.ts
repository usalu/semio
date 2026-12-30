import { expect, test } from "bun:test";
import ts from "typescript";
import { relativeSpecifiersOfSourceV1 } from "../../../📸️snapshot/🧱️module-cut/🟦️.ts";
import fixture from "./closure.json";

test("the stage sweep does not take runtime dependencies on command orchestration", async () => {
  const source = await Bun.file(new URL("../🟦️.ts", import.meta.url)).text();
  const runtime = relativeSpecifiersOfSourceV1(source);
  const independent = ts.preProcessFile(source, true).importedFiles.map(file => file.fileName);
  for (const specifier of fixture.excluded) {
    expect(runtime).not.toContain(specifier);
    expect(independent).not.toContain(specifier);
  }
});
