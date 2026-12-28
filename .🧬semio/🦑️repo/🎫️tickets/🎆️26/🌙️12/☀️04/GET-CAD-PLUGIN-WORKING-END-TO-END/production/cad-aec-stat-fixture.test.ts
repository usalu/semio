import { expect, mock, test } from "bun:test";
import { Box3, Vector3, Triangle } from "three";
import Ajv from "ajv";
import { resolve } from "node:path";

const cad = "✏️s/🔌️plugins/📐️cad";
const artifact = `${cad}/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any`;
const definitions = `${artifact}/📚️examples/🖼️assets/🏗️modelDefinitions`;
const fixture = `${artifact}/✏️editor/📌️panels/🔍️inspection/🏗️aec-stats/🧪️tests/🧫️fixtures/🔣️.csv`;

type Vec = [number, number, number];
type Context = {
  model: { positions: Vector3[]; volume: number; area: number };
  objects: object[];
  kernel: Record<string, () => Promise<number | void>>;
};
const computers = new Map<string, (ctx: Context) => Promise<Record<string, number>>>();
const geometry = (size: Vec) => {
  const corners: Vector3[] = [];
  for (const x of [0, size[0]]) {
    for (const y of [0, size[1]]) {
      for (const z of [0, size[2]]) corners.push(new Vector3(x, y, z));
    }
  }
  const diagonal = corners[0]!.distanceTo(corners[7]!);
  if (diagonal === 0) return { corners: [], area: 0, volume: 0 };
  const sizeFromBounds = new Box3().setFromPoints(corners).getSize(new Vector3());
  const faceArea = ([a, b, c, d]: number[]) =>
    new Triangle(corners[a!]!, corners[b!]!, corners[c!]!).getArea()
    + new Triangle(corners[a!]!, corners[c!]!, corners[d!]!).getArea();
  const area = size[2] === 0 ? faceArea([0, 4, 6, 2]) : [
    [0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5],
  ].reduce((sum, face) => sum + faceArea(face), 0);
  return { corners, area, volume: sizeFromBounds.x * sizeFromBounds.y * sizeFromBounds.z };
};

mock.module("@semio-tech/cad-js", () => ({ core: {
  bboxSizesFromPositions: (positions: Vector3[]) => {
    const { x, y, z } = new Box3().setFromPoints(positions).getSize(new Vector3());
    return { sizeX: x, sizeY: y, sizeZ: z };
  },
  collectFaceRefsForObjects: (model: Context["model"]) => model.area ? ["face"] : [],
  collectSolidRefsForObjects: (model: Context["model"]) => model.volume ? ["solid"] : [],
  collectVertexPositionsForObjects: (model: Context["model"]) => model.positions,
  registerStatComputer: (id: string, compute: (ctx: Context) => Promise<Record<string, number>>) => {
    computers.set(id, compute);
    return () => computers.delete(id);
  },
  registerImportProfile: () => () => {},
  registerPropertyComputer: () => () => {},
  registerTransformationApplier: () => () => {},
  qualifiedTransformationId: (definition: string, id: string) => `${definition}/${id}`,
  solidRef: (id: string) => id,
} }));

const energy = await import(resolve(`${cad}/🧩️extensions/🔥️aec-building-energy/🟦️.ts`));
const structure = await import(resolve(`${cad}/🧩️extensions/🏛️aec-building-structure/🟦️.ts`));
energy.register();
structure.register();

const stats = {
  energy: ["energy.demand", "🔥️aec.building.energy/📊️statDefinitions/🔣️energydemand.json"],
  structure: ["structure.stability", "🏛️aec.building.structure/📊️statDefinitions/🔣️stability.json"],
} as const;
for (const row of (await Bun.file(fixture).text()).trim().split("\n").slice(1)) {
  const [name, stat, ...numbers] = row.split(",");
  const [count, volume, area, x, y, z, ...expected] = numbers.map(Number);
  test(name!, async () => {
    const [id, file] = stats[stat as keyof typeof stats];
    const definition = await Bun.file(`${definitions}/${file}`).json();
    const keys: string[] = definition.outputs.map(({ key }: { key: string }) => key);
    const shape = geometry([x!, y!, z!]);
    expect(shape.volume).toBeCloseTo(volume!, 12);
    if (stat === "energy") expect(shape.area).toBeCloseTo(area!, 12);
    const values = count === 0 ? Object.fromEntries(keys.map((key) => [key, 0])) : await computers.get(id)!({
      model: { positions: shape.corners, volume: shape.volume, area: shape.area },
      objects: Array.from({ length: count! }, () => ({})),
      kernel: {
        syncSolidsFromModel: async () => {},
        solidVolume: async () => shape.volume,
        faceArea: async () => shape.area,
      },
    });
    expect(Object.keys(values).sort()).toEqual([...keys].sort());
    keys.forEach((key, index) => {
      const target = expected[index]!;
      expect(Math.abs(values[key]! - target)).toBeLessThanOrEqual(1e-12 * Math.max(1, Math.abs(target)));
    });
  });
}


const contributionFixtures = `${artifact}/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🧫️fixtures/🔌️aec-contributions.json`;
const forestFixture = `${artifact}/📚️examples/🖼️assets/🎮️play/🔣️.json`;
const validator = new Ajv().compile({
  type: "object",
  required: ["pluginId", "topicContribution"],
  properties: {
    pluginId: { type: "string", pattern: "^cad-extension-aec-building-(energy|structure)$" },
    topicContribution: {
      type: "object",
      required: ["topic", "payload"],
      properties: {
        topic: { const: "cad.computer" },
        payload: {
          type: "object",
          required: ["appId", "moduleId", "computersJson"],
          properties: {
            appId: { const: "cad-play" },
            moduleId: { enum: ["aec-building-energy", "aec-building-structure"] },
            computersJson: { type: "string" },
          },
        },
      },
    },
  },
});

for (const row of await Bun.file(contributionFixtures).json()) {
  test(`${row.id} authored roster and forest model/selection metrics`, async () => {
    const fixtureStat = Object.values(stats).find(([id]) => id === row.id)!;
    const definition = await Bun.file(`${definitions}/${fixtureStat[1]}`).json();
    expect(validator(row.contribution)).toBe(true);
    expect(row.contribution.pluginId).toBe(`cad-extension-${row.module}`);
    const payload = row.contribution.topicContribution.payload;
    expect(payload.moduleId).toBe(row.module);
    const roster = JSON.parse(payload.computersJson);
    expect(roster.statComputers).toEqual([definition.id]);
    expect(definition.label.native).toEqual(row.label);
    expect(definition.scopes).toEqual(["model", "selection"]);
    expect(definition.outputs.some(({ key }: { key: string }) => key === row.probe)).toBe(true);
    const forest = await Bun.file(forestFixture).json();
    const model = forest.models.find(({ id }: { id: string }) => id === roster.modelDefinitionIds.at(-1)).model;
    const source = model.objects.find(({ id }: { id: string }) => id === row.forest.selection);
    const { vertices, edges, wires, faces } = model.geometry;
    const point = (id: string) => new Vector3(...vertices.find((vertex: { id: string }) => vertex.id === id).position as Vec);
    const wireEdges = (id: string) => wires.find((wire: { id: string }) => wire.id === id).edgeIds
      .map((edgeId: string) => edges.find((edge: { id: string }) => edge.id === edgeId));
    const isEnergy = row.module === "aec-building-energy";
    const calc = computers.get(row.id)!;
    for (const scope of ["model", "selection"] as const) {
      const objects = scope === "model" ? model.objects.filter(({ typology }: { typology: string }) => definition.sources.typologies.includes(typology)) : [source];
      let area = 0;
      const positions: Vector3[] = [];
      for (const { primitives } of objects) {
        if (primitives.surface) {
          const face = faces.find(({ id }: { id: string }) => id === primitives.surface);
          const origin = new Vector3(...face.surface.origin as Vec);
          for (const wire of face.wireIds) {
            for (const edge of wireEdges(wire)) {
              const [a, b] = edge.vertexIds.map(point);
              area += new Triangle(origin, a, b).getArea();
              positions.push(a, b);
            }
          }
        } else {
          for (const edge of wireEdges(primitives.curve)) positions.push(...edge.vertexIds.map(point));
        }
      }
      const measured = await calc({
        model: { positions, volume: 0, area },
        objects,
        kernel: { syncSolidsFromModel: async () => {}, faceArea: async () => area },
      });
      expect(measured[row.forest.output]).toBeCloseTo(row.forest[`${scope}Value`], 12);
      if (scope === "model") {
        const value = measured[row.forest.output]!;
        expect(isEnergy ? `${value.toFixed(3)} m²` : `${(value * 100).toFixed(1)} %`).toBe(row.forest.formatted);
      }
    }
  });
}
