/** 🏷️ Tags carry a title in every language: the subject states the contract with the owned `Tag` shape and the language list of the twin, ajv judges every tag against `$defs/Tag`.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧬️schema/🔣️.json — `$defs/Tag`
 */
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { LANGUAGES } from "../../🧬️schema/🟦️.ts";
import type { Tag } from "../../🧬️schema/🟦️.ts";
import { STAFFAGE_ROOT } from "../🧰️support/🧰️.ts";

const schema = JSON.parse(readFileSync(join(STAFFAGE_ROOT, "🧬️schema/🔣️.json"), "utf8"));
const ajv = new Ajv({ strict: true, allErrors: true });
ajv.addSchema(schema);
const conforms = ajv.compile({ $ref: `${schema.$id}#/$defs/Tag` });

const SLUG = /^[a-z0-9]+(?:-[a-z0-9]+)*$/u;
const object = (value: unknown): value is Record<string, unknown> => typeof value === "object" && value !== null && !Array.isArray(value);
const titled = (value: unknown): boolean => object(value) && Object.keys(value).length === LANGUAGES.length && LANGUAGES.every((language) => typeof value[language] === "string" && (value[language] as string).length > 0);
const isTag = (value: unknown): boolean => object(value) && Object.keys(value).length === 2 && typeof value.id === "string" && value.id.length <= 64 && SLUG.test(value.id) && titled(value.title);

const ACCEPTED = { id: "second-hand", title: { en: "second-hand", de: "gebraucht" } };
const REFUSED: readonly unknown[] = ["second-hand", { id: "second-hand" }, { id: "second-hand", title: { en: "second-hand" } }, { id: "second-hand", title: { en: "second-hand", de: "" } }, { id: "Second Hand", title: { en: "a", de: "b" } }, { id: "a", title: { en: "a", de: "b" }, note: 1 }];

const catalog = join(STAFFAGE_ROOT, "🗂️catalog");
const documents = readdirSync(catalog, { withFileTypes: true })
  .filter((category) => category.isDirectory() && category.name !== "🎭️styles")
  .flatMap((category) => readdirSync(join(catalog, category.name), { withFileTypes: true }).filter((asset) => asset.isDirectory()).map((asset) => join(catalog, category.name, asset.name, "🔣️.json")))
  .map((file) => {
    const { id, tags } = (JSON.parse(readFileSync(file, "utf8")) as { asset: { id: string; tags: readonly unknown[] } }).asset;
    return { id, tags };
  });

const MINIMUM_ASSETS = 375;
const judge = (verdict: (tag: unknown) => boolean) => {
  const withoutTags = documents.filter((asset) => asset.tags.length === 0).map((asset) => asset.id);
  const nonconforming = documents.flatMap((asset) => asset.tags.filter((tag) => !verdict(tag)).map((tag) => `${asset.id}: ${JSON.stringify(tag)}`));
  const duplicates = documents.filter((asset) => new Set((asset.tags as readonly Tag[]).map((tag) => tag.id)).size !== asset.tags.length).map((asset) => asset.id);
  return { enough: documents.length >= MINIMUM_ASSETS, withoutTags, nonconforming, duplicates };
};

const repeatedTitles = (language: "en" | "de") =>
  documents.filter((asset) => {
    const titles = (asset.tags as readonly Tag[]).map((tag) => tag.title[language].toLowerCase());
    return new Set(titles).size !== titles.length;
  }).map((asset) => `${asset.id} ${language}`);

const consistency = () => {
  const titles = new Map<string, Tag["title"]>();
  const conflicts: string[] = [];
  for (const asset of documents)
    for (const tag of asset.tags as readonly Tag[]) {
      const known = titles.get(tag.id);
      if (known === undefined) titles.set(tag.id, tag.title);
      else if (known.en !== tag.title.en || known.de !== tag.title.de) conflicts.push(`${asset.id}: ${tag.id}`);
    }
  const translated = [...titles.values()].filter((title) => title.en !== title.de).length;
  return { conflicts, manyTags: titles.size > 1000, mostTranslated: translated / titles.size > 0.6 };
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "tag-definition": {
      subject: () => ({ projection: { accepted: isTag(ACCEPTED), refused: REFUSED.map((value) => !isTag(value)) } }),
      oracle: () => ({ projection: { accepted: conforms(ACCEPTED) === true, refused: REFUSED.map((value) => conforms(value) === false) } }),
    },
    "catalog-conforms": {
      subject: () => ({ projection: judge(isTag) }),
      oracle: () => ({ projection: judge((tag) => conforms(tag) === true) }),
    },
    "titles-distinct": {
      subject: () => ({ projection: { en: repeatedTitles("en"), de: repeatedTitles("de") } }),
      oracle: () => {
        const clean = documents.filter((asset) => asset.tags.every((tag) => conforms(tag) === true));
        const repeated = (language: "en" | "de") => documents.filter((asset) => clean.includes(asset)).filter((asset) => {
          const titles = (asset.tags as readonly Tag[]).map((tag) => tag.title[language].toLowerCase());
          return new Set(titles).size !== titles.length;
        }).map((asset) => `${asset.id} ${language}`);
        return { projection: { en: repeated("en"), de: repeated("de") } };
      },
    },
    "titles-consistent": {
      subject: () => {
        const result = consistency();
        assert.equal(result.manyTags, true);
        return { projection: result };
      },
      oracle: () => {
        const known = new Map<string, string>();
        const conflicts: string[] = [];
        for (const asset of documents)
          for (const tag of asset.tags) {
            if (conforms(tag) !== true) continue;
            const { id, title } = tag as Tag;
            const key = JSON.stringify([title.en, title.de]);
            if (!known.has(id)) known.set(id, key);
            else if (known.get(id) !== key) conflicts.push(`${asset.id}: ${id}`);
          }
        const translated = [...known.values()].filter((key) => { const [en, de] = JSON.parse(key) as [string, string]; return en !== de; }).length;
        return { projection: { conflicts, manyTags: known.size > 1000, mostTranslated: translated / known.size > 0.6 } };
      },
    },
  },
});
