/** 🧾️ Describes the exact portable payload accepted by an artifact publication. */
import { validateJsonSchemaSubset } from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { isArtifactSourceNameV1 } from "../📥️sources/🟦️.ts";
import schema from "./🧬️.json" with { type: "json" };

export type ArtifactInventoryFileV1 = Readonly<{ name: string; byteLength: number; sha256: string }>;
export type ArtifactInventoryV1 = Readonly<{ version: 1; owner: string; files: readonly ArtifactInventoryFileV1[] }>;
type InspectedArtifact = Readonly<{
  owner: string;
  files: readonly string[];
  fileDigests?: Readonly<Record<string, string>>;
  fileBytes?: Readonly<Record<string, number>>;
}>;

/** 📋️ Freezes sorted publication facts without retaining producer paths or bytes. */
export function createArtifactInventoryV1(owner: string, rows: readonly ArtifactInventoryFileV1[]): ArtifactInventoryV1 {
  if (rows.length > schema.properties.files.maxItems) throw Error("Artifact payload inventory exceeds its file bound");
  const files = rows.map(({ name, byteLength, sha256 }) => ({ name, byteLength, sha256 }));
  files.sort((left, right) => left.name < right.name ? -1 : left.name > right.name ? 1 : 0);
  return parseArtifactInventoryV1({ version: 1, owner, files });
}

/** 🔏️ Validates an external receipt and requires distinct, ordered, canonical payload names. */
export function parseArtifactInventoryV1(input: unknown): ArtifactInventoryV1 {
  if (validateJsonSchemaSubset(schema, input).length) throw Error("Invalid artifact payload inventory");
  const receipt = input as ArtifactInventoryV1;
  let previous = "";
  const files = receipt.files.map(({ name, byteLength, sha256 }) => {
    if (name <= previous || !isArtifactSourceNameV1(name)) throw Error("Noncanonical artifact payload name");
    previous = name;
    return Object.freeze({ name, byteLength, sha256 });
  });
  return Object.freeze({ version: 1, owner: receipt.owner, files: Object.freeze(files) });
}

/** 🔬️ Compares trusted publication facts with one complete, custody-bound payload inspection. */
export function verifyArtifactInventoryV1(receipt: ArtifactInventoryV1, observed: InspectedArtifact): boolean {
  const { fileDigests, fileBytes } = observed;
  if (receipt.owner !== observed.owner || receipt.files.length !== observed.files.length || !fileDigests || !fileBytes) return false;
  const names = [...observed.files].sort();
  return receipt.files.every((file, index) => file.name === names[index] &&
    Object.hasOwn(fileDigests, file.name) && fileDigests[file.name] === file.sha256 &&
    Object.hasOwn(fileBytes, file.name) && fileBytes[file.name] === file.byteLength);
}
