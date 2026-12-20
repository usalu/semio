import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { compositionLawGroups, inTargetFamily } from "./🟦️.ts";

test("the 2D project target runs the example export and mounted viewer laws", () => {
  const project = JSON.parse(readFileSync(new URL("../../📦️packages/🦀️rust/📋️project.json", import.meta.url), "utf8"));
  const command: string = project.targets["test-generation2d"].options.command;
  const selection = command.match(/(?:^|\s)--test\s+(\S+)/)?.[1];
  expect(selection).toBeDefined();
  const targets = compositionLawGroups().filter(group => inTargetFamily(group.target.name, selection)).map(group => group.target.name);
  expect(targets).toContain("generation2d-example-export");
  expect(targets).toContain("generation2d-mounted-viewer");
});
