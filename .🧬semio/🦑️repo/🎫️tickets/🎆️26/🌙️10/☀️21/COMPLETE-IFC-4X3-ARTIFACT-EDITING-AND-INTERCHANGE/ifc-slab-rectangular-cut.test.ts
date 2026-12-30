import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
const captureDir = process.env.IFC_CAPTURE_DIR ?? fileURLToPath(new URL("./🗑️generated/", import.meta.url));
import cases from "./ifc-slab-rectangular-opening-cases.json";
import schema from "./ifc-slab-rectangular-opening.schema.json";
import { inspectIfc4x3RectangularSlabCutTarget, insertIfc4x3RectangularSlabCut } from "./ifc-slab-rectangular-cut.ts";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),
  {
    parseIfc4x3Step,
    writeIfc4x3Step,
    ifcReal
  } = await import(root + "/🚪️io/step.ts"),
  {
    IfcEditHistory
  } = await import(root + "/🧬️schema/🧬️mutations/🟦️.ts"),
  {
    validateIfc4x3Express
  } = await import(root + "/🧬️schema/⚖️validation/population.ts");
const source = async () => {
  let s = await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url), "utf8");
  s = s.replace("#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,0.2);", "#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,3.);").replace("#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3.);", "#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,0.2);").replace("#21=IFCWALL(", "#21=IFCSLAB(");
  const snap = await parseIfc4x3Step(s);
  snap.entities = snap.entities.filter((e: {
    id: bigint;
  }) => e.id <= 25n);
  return snap;
};
const command = {
  hostId: 21n,
  position: {
    x: 0,
    y: 0
  },
  length: 1,
  width: 1,
  openingGuid: "0JJJJJJJJJJJJJJJJJJJJJ",
  relationGuid: "0KKKKKKKKKKKKKKKKKKKKK"
};
test("schema vectors, reversible native diff and exact original rows", async () => {
  expect(new Ajv().compile(schema)(cases)).toBe(true);
  for (const row of cases) {
    const s = await source(),
      before = structuredClone(s),
      input = {
        ...command,
        position: {
          x: row.x,
          y: row.y
        },
        length: row.length,
        width: row.width
      };
    expect(await inspectIfc4x3RectangularSlabCutTarget(s, {
      hostId: 21n
    })).toEqual({
      hostId: 21n,
      length: 4,
      width: 3,
      depth: 0.2
    });
    if (!row.accepted) {
      await expect(insertIfc4x3RectangularSlabCut(s, input)).rejects.toThrow();
      continue;
    }
    const diff = await insertIfc4x3RectangularSlabCut(s, input);
    expect(s).toEqual(before);
    const h = await IfcEditHistory.create(s),
      old = await writeIfc4x3Step(s);
    await h.executeAsync({
      mutation: "applyDiff",
      diff
    }, 0);
    expect(h.snapshot.entities.slice(0, 25)).toEqual(before.entities);
    const validation = await validateIfc4x3Express(h.snapshot);
    expect([validation.complete, validation.valid, validation.diagnostics.length]).toEqual([true, true, 0]);
    const text = await writeIfc4x3Step(h.snapshot);
    if (row.name === "centered through cut") await writeFile(resolve(captureDir, "ifc-slab-rectangular-cut.ifc"), text);
    await h.undoAsync(1);
    expect(await writeIfc4x3Step(h.snapshot)).toBe(old);
    await h.redoAsync(2);
    expect(await writeIfc4x3Step(h.snapshot)).toBe(text);
  }
});
test("unsupported, shared, existing void and invalid units refuse", async () => {
  for (const kind of ["shared", "existing", "unit", "axis", "host"]) {
    const s = await source(),
      row = (id: bigint) => s.entities.find((e: {
        id: bigint;
      }) => e.id === id);
    if (kind === "shared") s.entities.push({
      id: 40n,
      name: "IFCSHAPEREPRESENTATION",
      complex: [],
      args: [{
        kind: "reference",
        value: 4n
      }, {
        kind: "string",
        value: "Body"
      }, {
        kind: "string",
        value: "SweptSolid"
      }, {
        kind: "aggregate",
        value: [{
          kind: "reference",
          value: 18n
        }]
      }]
    });
    if (kind === "existing") s.entities.push({
      id: 40n,
      name: "IFCRELVOIDSELEMENT",
      complex: [],
      args: [{
        kind: "string",
        value: "0LLLLLLLLLLLLLLLLLLLLL"
      }, {
        kind: "unset"
      }, {
        kind: "unset"
      }, {
        kind: "unset"
      }, {
        kind: "reference",
        value: 21n
      }, {
        kind: "reference",
        value: 999n
      }]
    });
    if (kind === "unit") row(7n).args[8] = {
      kind: "unset"
    };
    if (kind === "axis") row(15n).args[0].value[0] = {
      kind: "integer",
      value: 1n
    };
    if (kind === "host") row(21n).name = "IFCWALL";
    const before = structuredClone(s);
    await expect(inspectIfc4x3RectangularSlabCutTarget(s, {
      hostId: 21n
    }), kind).rejects.toThrow();
    await expect(insertIfc4x3RectangularSlabCut(s, command), kind).rejects.toThrow();
    expect(s).toEqual(before);
  }
});
test("millimetre target under rotated elevated storey and cancellation", async () => {
  const s = await source(),
    row = (id: bigint) => s.entities.find((e: {
      id: bigint;
    }) => e.id === id);
  row(5n).args[2] = {
    kind: "enum",
    value: "MILLI"
  };
  row(17n).args[3] = ifcReal(4000);
  row(17n).args[4] = ifcReal(3000);
  row(18n).args[3] = ifcReal(200);
  s.entities.push({
    id: 40n,
    name: "IFCCARTESIANPOINT",
    complex: [],
    args: [{
      kind: "aggregate",
      value: [ifcReal(10000), ifcReal(20000), ifcReal(5000)]
    }]
  }, {
    id: 41n,
    name: "IFCDIRECTION",
    complex: [],
    args: [{
      kind: "aggregate",
      value: [ifcReal(0), ifcReal(1), ifcReal(0)]
    }]
  }, {
    id: 42n,
    name: "IFCAXIS2PLACEMENT3D",
    complex: [],
    args: [{
      kind: "reference",
      value: 40n
    }, {
      kind: "reference",
      value: 3n
    }, {
      kind: "reference",
      value: 41n
    }]
  });
  row(10n).args[1] = {
    kind: "reference",
    value: 42n
  };
  expect(await inspectIfc4x3RectangularSlabCutTarget(s, {
    hostId: 21n
  })).toEqual({
    hostId: 21n,
    length: 4,
    width: 3,
    depth: 0.2
  });
  const diff = await insertIfc4x3RectangularSlabCut(s, {
      ...command,
      position: {
        x: 1,
        y: 0.5
      }
    }),
    h = await IfcEditHistory.create(s);
  await h.executeAsync({
    mutation: "applyDiff",
    diff
  }, 0);
  await writeFile(resolve(captureDir, "ifc-slab-rectangular-cut-mm.ifc"), await writeIfc4x3Step(h.snapshot));
  const controller = new AbortController();
  controller.abort();
  await expect(insertIfc4x3RectangularSlabCut(s, command, {
    signal: controller.signal
  })).rejects.toThrow();
});
test("duplicate GUID, extra references, malformed void and near-contact refuse", async () => {
  const near = await source();
  await expect(insertIfc4x3RectangularSlabCut(near, {
    ...command,
    position: {
      x: 1.5 - Number.EPSILON,
      y: 0
    }
  })).rejects.toThrow();
  await expect(insertIfc4x3RectangularSlabCut(near, {
    ...command,
    openingGuid: "0EEEEEEEEEEEEEEEEEEEEE"
  })).rejects.toThrow();
  const shared = await source();
  shared.entities.push({
    id: 40n,
    name: "IFCRECTANGLEPROFILEDEF",
    complex: [],
    args: [{
      kind: "enum",
      value: "AREA"
    }, {
      kind: "unset"
    }, {
      kind: "reference",
      value: 17n
    }, ifcReal(2), ifcReal(2)]
  });
  await expect(inspectIfc4x3RectangularSlabCutTarget(shared, {
    hostId: 21n
  })).rejects.toThrow();
  const malformed = await source();
  malformed.entities.push({
    id: 40n,
    name: "IFCRELVOIDSELEMENT",
    complex: [],
    args: []
  });
  await expect(inspectIfc4x3RectangularSlabCutTarget(malformed, {
    hostId: 21n
  })).rejects.toThrow();
});
