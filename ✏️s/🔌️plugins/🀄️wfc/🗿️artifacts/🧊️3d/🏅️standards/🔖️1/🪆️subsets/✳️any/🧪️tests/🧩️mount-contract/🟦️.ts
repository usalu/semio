// 🧩️ The wfc3d mount contract, read from the SAME committed fixture the Rust and Python halves read.
// Nothing here transcribes an id: the fixture is the one statement of what this artifact mounts, so a
// drift shows up in three languages at once instead of in one.

import { describe, expect, it } from "bun:test";
import Ajv from "ajv";

import contract from "../🧫️fixtures/🧩️mount-contract/🔣️.json";
import retunes from "../🧫️fixtures/🧬️mutations/⚙️change-solver/⚙️retunes/🦠️mutation/🔣️.json";
import rejection from "../🧫️fixtures/🧬️mutations/⚙️change-solver/⛔️rejects-zero-attempts/🦠️mutation/🔣️.json";
import solverSchema from "../../🧬️schema/🧬️mutations/⚙️change-solver/🧬️schema/🔣️.json";
import mutationSchema from "../../🧬️schema/🧬️mutations/🔣️.json";
import narrows from "../🧫️fixtures/🧬️mutations/🚧️restrict-slot/🚧️narrows-room-a-to-the-room-tile/🦠️mutation/🔣️.json";
import lifts from "../🧫️fixtures/🧬️mutations/🚧️restrict-slot/🔓️lifts-the-restriction-on-room-a/🦠️mutation/🔣️.json";
import narrowedDocument from "../🧫️fixtures/🧬️mutations/🚧️restrict-slot/🚧️narrows-room-a-to-the-room-tile/📸️snapshot/➡️after/🔣️.json";
import narrowedDiff from "../🧫️fixtures/🧬️mutations/🚧️restrict-slot/🚧️narrows-room-a-to-the-room-tile/🔺️diff/🔣️.json";
import restrictSchema from "../../🧬️schema/🧬️mutations/🚧️restrict-slot/🧬️schema/🔣️.json";
import snapshotSchema from "../../🧬️schema/📸️snapshot/🔣️.json";
import diffSchema from "../../🧬️schema/🔺️diff/🔣️.json";
import { WFC3D_MUTATION_KINDS } from "../../🧬️schema/🧬️mutations/🟦️.ts";

const SURFACE = /^(?<kind>[a-z0-9.]+)@(?<standard>[^/]+)\/(?<subset>[^#]+)#(?<role>editor|viewer)$/u;

describe("wfc3d mount contract", () => {
  it.each([
    ["editor", contract.editorAppId],
    ["viewer", contract.viewerAppId],
  ])("%s app id is a canonical surface id for this artifact's own dialect", (role, id) => {
    const match = SURFACE.exec(id);
    expect(match?.groups, `${id} is not a canonical surface id`).toBeDefined();
    expect(match?.groups?.kind).toBe("s.wfc.wfc3d");
    expect(match?.groups?.standard).toBe("1");
    expect(match?.groups?.subset).toBe("*");
    expect(match?.groups?.role).toBe(role);
  });

  it("mounts the shared graph window beside its own 3d preview, and one read-only viewer window", () => {
    expect(contract.editorWindowKinds).toEqual(["wfc-graph", "wfc-3d-preview"]);
    expect(contract.viewerWindowKinds).toEqual(["wfc-3d-view"]);
  });

  it("declares the typed mutation roster, including persisted solver settings", () => {
    expect(contract.mutations).toEqual([...WFC3D_MUTATION_KINDS]);
    expect(contract.mutations).toContain("change-solver");
    expect(new Set(contract.mutations).size).toBe(contract.mutations.length);
  });

  it("binds the persisted solver command to its accepted and rejected wire shapes", () => {
    const solverVariant = mutationSchema.oneOf.find((variant) => variant.required.includes("ChangeSolver"));
    expect(solverVariant).toBeDefined();
    const validate = new Ajv({ strict: false }).addSchema(solverSchema).compile(solverVariant!);
    expect(validate(retunes), JSON.stringify(validate.errors)).toBe(true);
    expect(validate(rejection)).toBe(false);
  });

  it("binds the slot restriction to its wire, document and delta shapes", () => {
    const restrictVariant = mutationSchema.oneOf.find((variant) => variant.required.includes("RestrictSlot"));
    const validate = new Ajv({ strict: false }).addSchema(restrictSchema).compile(restrictVariant!);
    expect(validate(narrows), JSON.stringify(validate.errors)).toBe(true);
    expect(validate(lifts), JSON.stringify(validate.errors)).toBe(true);
    expect(validate({ RestrictSlot: { id: "room-a", tileIds: ["room", "room"] } })).toBe(false);
    const document = new Ajv({ strict: false }).compile(snapshotSchema);
    expect(document(narrowedDocument), JSON.stringify(document.errors)).toBe(true);
    const slotPatch = diffSchema.properties.slots.properties.modified.items.properties.patch;
    const patch = new Ajv({ strict: false }).compile(slotPatch);
    expect(patch(narrowedDiff.slots.modified[0]!.patch), JSON.stringify(patch.errors)).toBe(true);
  });

  it("answers its solve on the semio.infer cold-job route", () => {
    expect(contract.inferenceToolId).toBe("s.wfc.wfc3d.solve");
    expect(contract.inferenceJobKind).toBe("semio.infer");
    expect(contract.inferencePayloadSchema).toBe("s.wfc.wfc3d.inference.request.v1");
  });

  it("localizes every bundled example in English and German", () => {
    expect(contract.examples).toHaveLength(3);
    for (const example of contract.examples) {
      expect(Object.keys(example.label).sort()).toEqual(["de", "en"]);
      expect(example.slots).toBeGreaterThan(0);
    }
  });
});
