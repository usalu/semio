/** 🧬️ The handcrafted protobuf, GraphQL and TypeScript twins of VDI 3805 state every record, field and enum member of their JSON Schemas; `protobufjs` and `graphql` judge them independently of our own schema engine.
 * @see https://protobuf.dev/reference/protobuf/proto3-spec/
 * @see https://spec.graphql.org/October2021/ */
import { describe, expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { buildSchema, isEnumType, isObjectType, isUnionType } from "graphql";
import protobuf from "protobufjs";
import mutations from "../🧬️mutations/🔣️.json" with { type: "json" };
import inferences from "../💡️inferences/🔣️.json" with { type: "json" };
import diff from "../🔺️diff/🔣️.json" with { type: "json" };
import snapshot from "../📸️snapshot/🔣️.json" with { type: "json" };
import artifact from "../🔣️.json" with { type: "json" };
import { parseSheetAttributes, parseVdiUnit } from "../🟦️.ts";
import rowIds from "../../🧪️tests/🧫️fixtures/🧭️row-ids/🔣️.json" with { type: "json" };
import { parseVdi3805Mutation } from "../🧬️mutations/🟦️.ts";

type Node = Record<string, any>;
const read = (path: string): string => readFileSync(new URL(path, import.meta.url), "utf8");
const preamble = "enum StateClass { ARTIFACT CONFIG PRESENCE TRANSIENT }\nscalar Long\ndirective @state(class: StateClass!) on FIELD_DEFINITION\ndirective @derived on FIELD_DEFINITION\ntype Query { ok: Boolean }\n";
const facets = {
  artifact: { documents: [artifact], folders: [""] },
  exchange: { documents: [snapshot, diff, inferences], folders: ["📸️snapshot/", "🔺️diff/", "🧬️mutations/", "💡️inferences/"] },
} satisfies Record<string, { documents: Node[]; folders: string[] }>;
const documentsById = new Map<string, Node>([artifact, snapshot, diff, inferences].map((document) => [document.$id, document]));
const nullable = (node: Node, home: Node): boolean => {
  if (typeof node.$ref === "string") {
    const [id, pointer] = node.$ref.split("#") as [string, string];
    const document = id === "" ? home : documentsById.get(id)!;
    return nullable(pointer.split("/").slice(1).reduce((at, key) => at[key], document), document);
  }
  return [node.type].flat().includes("null") || (node.anyOf ?? []).some((branch: Node) => nullable(branch, home));
};
const lower = (name: string): string => name[0]!.toLowerCase() + name.slice(1);
const enumTag = (type: string, member: string): string => `${type}_${member}`.replace(/([a-z0-9])([A-Z])/gu, "$1_$2").toUpperCase();
const records = (document: Node): [string, Node][] => [[document.title, document], ...Object.entries<Node>(document.$defs ?? {})];

for (const [name, { documents, folders }] of Object.entries(facets)) {
  describe(`vdi3805 ${name} twins`, () => {
    const root = new protobuf.Root();
    for (const folder of folders) protobuf.parse(read(`../${folder}🛰️.proto`), root);
    const schema = buildSchema(preamble + folders.map((folder) => read(`../${folder}🔗️.graphql`)).join("\n"));
    const scope = root.lookup("semio.s.norm_product_data.vdi3805") as protobuf.Namespace;
    const message = (key: string): protobuf.Type => (name === "artifact" ? (scope.lookup("artifact") as protobuf.Namespace) : scope).lookupType(key);

    test("resolve every type reference", () => {
      expect(() => root.resolveAll()).not.toThrow();
    });

    for (const [home, [key, node]] of documents.flatMap((document) => records(document).map((row) => [document, row] as const))) {
      if (node.type === "object") test(`${key} keeps its fields`, () => {
        const fields = Object.keys(node.properties).sort();
        const type = schema.getType(key);
        expect(message(key).fieldsArray.map((field) => protobuf.util.camelCase(field.name)).sort()).toEqual(fields.map((field) => protobuf.util.camelCase(field)));
        expect(isObjectType(type) ? Object.keys(type.getFields()).sort() : undefined).toEqual(fields);
        for (const field of isObjectType(type) ? Object.values(type.getFields()) : []) {
          const optional = !(node.required ?? []).includes(field.name) || nullable(node.properties[field.name], home);
          expect(String(field.type).endsWith("!"), `${key}.${field.name}`).toBe(!optional);
        }
      });
      if (node.enum !== undefined) test(`${key} keeps its members`, () => {
        const type = schema.getType(key);
        const holder = name === "artifact" ? (scope.lookup("artifact") as protobuf.Namespace) : scope;
        expect(isEnumType(type) ? type.getValues().map((value) => value.name) : undefined).toEqual(node.enum);
        expect(Object.keys(holder.lookupEnum(key).values)).toEqual(node.enum.map((member: string) => enumTag(key, member)));
      });
    }

    test("SheetAttributes keeps every branch", () => {
      const branches = (documents[0] as Node).$defs.SheetAttributes.oneOf as Node[];
      const union = schema.getType("SheetAttributes");
      const payload = message("SheetAttributes").oneofs.payload!.fieldsArray;
      expect(payload.map((field) => protobuf.util.camelCase(field.name))).toEqual(branches.map((branch) => branch.properties.kind.const));
      expect(isUnionType(union) ? union.getTypes().length : 0).toBe(branches.length);
      for (const [index, branch] of branches.entries()) {
        const fields = Object.keys(branch.properties).filter((field) => field !== "kind");
        const member = isUnionType(union) ? union.getTypes()[index]! : undefined;
        expect(Object.keys(member!.getFields())).toEqual(fields);
        expect((payload[index]!.resolve().resolvedType as protobuf.Type).fieldsArray.map((field) => protobuf.util.camelCase(field.name))).toEqual(fields.map((field) => protobuf.util.camelCase(field)));
      }
    });
  });
}

describe("vdi3805 mutation twins", () => {
  const leaves = mutations.oneOf.map((branch) => branch.required[0]!);
  const root = new protobuf.Root();
  for (const folder of facets.exchange.folders) protobuf.parse(read(`../${folder}🛰️.proto`), root);
  const schema = buildSchema(preamble + facets.exchange.folders.map((folder) => read(`../${folder}🔗️.graphql`)).join("\n"));

  test("list every leaf in schema order", () => {
    const union = schema.getType("Vdi3805Mutation");
    expect(isUnionType(union) ? union.getTypes().map((type) => type.name) : undefined).toEqual(leaves);
    expect(root.lookupType("semio.s.norm_product_data.vdi3805.Vdi3805Mutation").oneofs.kind!.fieldsArray.map((field) => protobuf.util.camelCase(field.name))).toEqual(leaves.map(lower));
  });

  for (const branch of mutations.oneOf) {
    const leaf = branch.required[0]!;
    test(`${leaf} keeps its payload`, () => {
      const id = (Object.values(branch.properties)[0] as { $ref: string }).$ref;
      const slug = id.split("/").at(-2)!;
      const document = readdirSync(new URL("../🧬️mutations/", import.meta.url)).filter((folder) => folder.endsWith(slug)).map((folder) => JSON.parse(read(`../🧬️mutations/${folder}/🧬️schema/🔣️.json`))).find((candidate) => candidate.$id === id);
      const fields = Object.keys(document.properties);
      const type = schema.getType(leaf);
      expect(isObjectType(type) ? Object.keys(type.getFields()) : undefined).toEqual(fields);
      expect(root.lookupType(`semio.s.norm_product_data.vdi3805.${leaf}`).fieldsArray.map((field) => protobuf.util.camelCase(field.name))).toEqual(fields);
    });
  }
});

describe("vdi3805 artifact reader", () => {
  test("agrees with the snapshot on quantity kinds and sheet attributes", () => {
    expect(artifact.$defs.VdiQuantityKind.enum).toEqual(snapshot.$defs.VdiQuantityKind.enum);
    for (const kind of snapshot.$defs.VdiQuantityKind.enum) {
      const unit = { symbol: "x", kind, delta: false, siFactor: 1 };
      expect(parseVdiUnit(unit as never, "$") as unknown).toEqual(unit);
    }
    const generic = { kind: "generic", entries: [{ key: "dn", value: "25", unit: null }] };
    expect(parseSheetAttributes(generic as never, "$") as unknown).toEqual(generic);
  });
});

test("accepts and refuses the ids of geometries and curves the row-id fixture lists", () => {
  const box = { minX: 0, minY: 0, minZ: 0, maxX: 1, maxY: 1, maxZ: 1 };
  const unit = { symbol: "%", kind: "dimensionless", delta: true, siFactor: 0.01 };
  for (const { id, accepted } of rowIds.mapIds) {
    for (const mutation of [{ AddGeometry: { geometry: { id, bbox: box, connections: [], parameters: {} } } }, { AddCurve: { curve: { id, xUnit: unit, yUnit: unit, points: [] } } }]) {
      const read = () => parseVdi3805Mutation(mutation as never, "$");
      if (accepted) expect(read() as unknown).toEqual(mutation);
      else expect(read).toThrow("pattern");
    }
  }
});

test("carries an extension field of any name", () => {
  for (const name of rowIds.extensionNames) {
    const newExtensions = { fields: { [name]: "value" } };
    for (const mutation of [{ ChangeCatalogExtensions: { newExtensions } }, { ChangeRecordExtensions: { id: "VLV-50-001", recordIndex: 1, newExtensions } }]) {
      expect(parseVdi3805Mutation(mutation as never, "$") as unknown).toEqual(mutation);
    }
  }
});
