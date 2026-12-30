/** 🏃️ The package test plan reaches the deployed descriptor and every committed cross-language witness. */
import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import plan from "../🧫️fixtures/🏃️package-runner/🔣️.json" with { type: "json" };
import roster from "../../../../../🌎️hub/🧩️compositions/📕️norm/🧩️composition/🔣️.json" with { type: "json" };
import { normPackageTestPlan, retainedRouteDeclarations } from "../🔬️typescript-package-commands/🟦️.ts";

const plugin = join(import.meta.dir, "../..");
const repoRoot = join(plugin, "../../..");

test("the runner resolves the deployed descriptor and all declared suites", () => {
  const actual = normPackageTestPlan(plugin, repoRoot);
  expect(actual.descriptors).toHaveLength(roster.owners.length);
  expect(actual.suites).toEqual(plan.suites.map(path => join(plugin, path)));
  expect(actual.suites.every(existsSync)).toBe(true);
  const descriptors = actual.descriptors.map(path => JSON.parse(readFileSync(path, "utf8")));
  expect(descriptors.map(descriptor => descriptor.manifest.pluginId)).toEqual(roster.owners.map(owner => owner.id));
  const editors = descriptors.flatMap(descriptor => descriptor.manifest.apps).filter((app: { role: string }) => app.role === "editor");
  expect(editors).toHaveLength(plan.expectedEditors);
  const cohort = JSON.parse(readFileSync(join(plugin, "📇️registry/🧬️contract/🧪️tests/🧫️fixtures/🧫️retained-command-dispositions/🔣️.json"), "utf8"));
  for (const app of cohort.apps) {
    const editor = editors.find((entry: { id: string }) => entry.id === app.controller);
    for (const route of cohort.routes) {
      const matches = retainedRouteDeclarations(editor, route.id);
      expect(matches).toHaveLength(1);
      expect(matches[0].semantics?.execution?.interactiveJob).toBe(route.admission);
    }
  }
});

test("retained route lookup distinguishes actions, commands and duplicates", () => {
  const action = { id: "setSelectedCheckId" };
  const command = { id: "setField" };
  const editor = { id: "editor", role: "editor", actions: [action, command], commands: [command, command, action] };
  expect(retainedRouteDeclarations(editor, action.id)).toEqual([action]);
  expect(retainedRouteDeclarations(editor, command.id)).toEqual([command, command]);
  expect(retainedRouteDeclarations(editor, "missing")).toEqual([]);
});
