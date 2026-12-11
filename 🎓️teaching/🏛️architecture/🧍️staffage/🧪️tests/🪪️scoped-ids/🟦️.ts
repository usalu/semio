/** 🪪️ Scene-scoped ids of a model document stay valid `Slug`s of at most 64 characters, deterministic and unique.
 *
 * THE REFERENCES are Ajv with the `Slug` of the staffage schema and with the kernel schema `semio.model/v1`; the oracle decides validity with Ajv and states the rule (readable head, `-`, 11 hexadecimal digits of the 53-bit hash of the full text) with its own `BigInt` arithmetic.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { ModelDocument } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { ID_MAX, scopedId } from "../../🔨️modules/🧊️volume/🪪️ids/🟦️.ts";
import { writeModel } from "../../🔨️modules/📤️export/🗿️model/🟦️.ts";
import type { Asset } from "../../🧬️schema/🟦️.ts";
import { STAFFAGE_ROOT } from "../🧰️support/🧰️.ts";

const read = (url: string) => JSON.parse(readFileSync(new URL(url, import.meta.url), "utf8"));
const staffage = read("../../🧬️schema/🔣️.json");
const isSlug = new Ajv({ strict: false }).compile({ $ref: "#/$defs/Slug", $defs: staffage.$defs });
const isModel = new Ajv({ strict: false, allErrors: true }).compile(read("../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧬️schema/🔣️.json"));

const words = ["reclaimed", "sandstone", "window", "surround", "mullion", "transom", "lintel", "keystone", "sill", "jamb"];
const name = (seed: number, length: number): string => {
  let out = "";
  for (let i = 0; out.length < length; i++) out += `${i === 0 ? "" : "-"}${words[(seed + i * 7) % words.length]}${(seed * 31 + i) % 10}`;
  return out.slice(0, length).replace(/-+$/u, "");
};

const U32 = (value: bigint): bigint => BigInt.asUintN(32, value);
const imul = (a: bigint, b: bigint): bigint => U32(a * b);
const referenceHash = (text: string): string => {
  let h1 = 0xdeadbeefn;
  let h2 = 0x41c6ce57n;
  for (let i = 0; i < text.length; i++) {
    const c = BigInt(text.charCodeAt(i));
    h1 = imul(h1 ^ c, 2654435761n);
    h2 = imul(h2 ^ c, 1597334677n);
  }
  h1 = imul(h1 ^ (h1 >> 16n), 2246822507n) ^ imul(h2 ^ (h2 >> 13n), 3266489909n);
  h2 = imul(h2 ^ (h2 >> 16n), 2246822507n) ^ imul(h1 ^ (h1 >> 13n), 3266489909n);
  return (4294967296n * (h2 & 2097151n) + h1).toString(16).padStart(14, "0").slice(0, 11);
};
const referenceScoped = (scene: string, id: string): string => {
  const full = `${scene}-${id}`;
  return full.length <= 64 ? full : `${full.slice(0, 52).replace(/-+$/u, "")}-${referenceHash(full)}`;
};

const scenes = ["s50-body", "s100-thermal", "s500-structure"];
const idsOfLongNames = (): Set<string> => {
  const ids = new Set<string>([name(1, 120), name(2, 120)]);
  for (let i = 0; i < 400; i++) ids.add(`${name(i % 7, 60)}-${i}`);
  for (let length = 1; length <= 120; length++) ids.add(name(length, length));
  return ids;
};

const exported = async (): Promise<ModelDocument[]> => {
  const asset = JSON.parse(readFileSync(`${STAFFAGE_ROOT}/🗂️catalog/🛋️furniture/operating-table/🔣️.json`, "utf8")).asset as Asset;
  const pose = asset.poses.find((p) => p.key !== true)!.id;
  const texts = [await writeModel(asset, { style: "realistic", pose }), await writeModel(asset, { style: "realistic", clip: asset.clips[0]!.id }), await writeModel(asset, { style: "realistic", pose, resolved: true })];
  return texts.map((text) => JSON.parse(text) as ModelDocument);
};

const idSummary = (documents: ModelDocument[]) => ({
  documents: documents.length,
  valid: documents.every((document) => isModel(document)),
  unique: documents.every((document) => [document.nodes, document.solids, document.materials, document.meshes, document.skins].every((list) => new Set(list.map((x) => x.id)).size === list.length)),
  bounded: documents.every((document) => [document.nodes, document.solids, document.materials, document.meshes, document.skins].every((list) => list.every((x) => x.id.length <= 64))),
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "short-id": {
      subject: () => {
        expect(scopedId("s50-body", "torso")).toBe("s50-body-torso");
        return { projection: { scoped: scopedId("s50-body", "torso") } };
      },
      oracle: () => ({ projection: { scoped: "s50-body-torso" } }),
    },
    "long-ids": {
      subject: () => {
        const made = new Map<string, string>();
        const ids = idsOfLongNames();
        for (const scene of scenes) {
          for (const id of ids) {
            const scoped = scopedId(scene, id);
            expect(scoped.length).toBeLessThanOrEqual(ID_MAX);
            expect(isSlug(scoped), scoped).toBe(true);
            expect(scopedId(scene, id)).toBe(scoped);
            expect(`${scene}-${id}`.startsWith(scoped.slice(0, 40))).toBe(true);
            const key = `${scene}\u0000${id}`;
            const clash = made.get(scoped);
            expect(clash === undefined || clash === key, `${scoped}: ${clash} and ${key}`).toBe(true);
            made.set(scoped, key);
          }
        }
        expect(`s50-body-${name(1, 120)}`.length).toBeGreaterThan(ID_MAX);
        return { projection: { scenes: scenes.length, ids: ids.size, scoped: made.size, valid: true, bounded: true, deterministic: true, headKept: true, distinct: true, overlongWithoutScoping: true } };
      },
      oracle: () => {
        const ids = idsOfLongNames();
        const made = new Map<string, string>();
        let valid = true, bounded = true, deterministic = true, headKept = true, distinct = true;
        for (const scene of scenes)
          for (const id of ids) {
            const scoped = referenceScoped(scene, id);
            valid &&= isSlug(scoped) as boolean;
            bounded &&= scoped.length <= 64;
            deterministic &&= scopedId(scene, id) === scoped && referenceScoped(scene, id) === scoped;
            headKept &&= `${scene}-${id}`.startsWith(scoped.slice(0, 40));
            const key = `${scene}\u0000${id}`;
            distinct &&= made.get(scoped) === undefined || made.get(scoped) === key;
            made.set(scoped, key);
          }
        return { projection: { scenes: scenes.length, ids: ids.size, scoped: made.size, valid, bounded, deterministic, headKept, distinct, overlongWithoutScoping: `s50-body-${name(1, 120)}`.length > 64 } };
      },
    },
    "exported-ids": {
      subject: async () => {
        const documents = await exported();
        for (const document of documents) {
          expect(isModel(document), JSON.stringify(isModel.errors?.slice(0, 3))).toBe(true);
          for (const list of [document.nodes, document.solids, document.materials, document.meshes, document.skins]) {
            const ids = list.map((x) => x.id);
            expect(new Set(ids).size).toBe(ids.length);
            for (const id of ids) expect(id.length, id).toBeLessThanOrEqual(ID_MAX);
          }
        }
        return { projection: { documents: documents.length, valid: true, unique: true, bounded: true } };
      },
      oracle: async () => ({ projection: idSummary(await exported()) }),
    },
  },
});
