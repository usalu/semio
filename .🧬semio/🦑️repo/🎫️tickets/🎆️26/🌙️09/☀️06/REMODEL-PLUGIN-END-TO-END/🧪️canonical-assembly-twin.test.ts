import { describe, expect, it } from "vitest";
import fixture from "../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧩️component-assembly/🧪️tests/🔗️durable.json";
import { parseRemodelingComponentAssembly } from "../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";

import { decodeRemodelingComponentAssembly } from "../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";

describe("canonical component assembly", () => {
  it("decodes the shared durable-reference fixture", () => {
    const assembly = parseRemodelingComponentAssembly(decodeRemodelingComponentAssembly(fixture));
    expect(assembly.components[0].mesh.childId).toBe("independent-mesh-tagged-twelve-chunks");
    expect(assembly.instances.map(instance => instance.id)).toEqual(["left", "right"]);
    expect(() => decodeRemodelingComponentAssembly({ ...fixture, components: [{}] })).toThrow();
  });
});
