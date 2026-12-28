import { expect, test } from "bun:test";
import { ifcUnitLabel, ifcProjectUnitLabels } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/ifc-units.ts";
import { createMaterialAssignmentDiff } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/material-authoring.ts";
import { inspectMaterials } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/material-inspector.ts";
import { createMaterialPanel } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/material-panel.ts";
import { inspectScalarProperties } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/properties.ts";

test("restored IFC modules resolve their live consumer contract", async () => {
  expect(ifcUnitLabel()).toBeUndefined();
  expect((await ifcProjectUnitLabels(new Map(), undefined, {})).size).toBe(0);
  for (const fn of [createMaterialAssignmentDiff, inspectMaterials, createMaterialPanel, inspectScalarProperties]) expect(typeof fn).toBe("function");
});
