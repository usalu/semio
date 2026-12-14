import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import Ajv from "ajv";
import { FONT_ASSET } from "../../../../../../../🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import { MODULE_BRIDGE_FILE, MODULE_SHARD_DIRECTORY } from "../../../../🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { nextActivationReceipt, publishActivationReceipt } from "../../🟦️.ts";
import { verifyPreparedServeInstanceV1 } from "../✅️prepared/🟦️.ts";
import fixture from "./layout-verify.json" with { type: "json" };

const fixtureSchema = {
  type: "object",
  additionalProperties: false,
  required: ["version", "cases"],
  properties: {
    version: { const: 1 },
    cases: {
      type: "array",
      items: {
        type: "object",
        additionalProperties: false,
        required: ["profile", "mutation", "accepted"],
        properties: {
          profile: { enum: ["prototype", "release"] },
          mutation: { enum: ["none", "foreign-roster", "foreign-profile", "source-component", "instance-component", "shared-byte", "equal-extra-extensions", "cancelled"] },
          accepted: { type: "boolean" },
        },
      },
    },
  },
};

function digest(files: readonly (readonly [string, string])[]): string {
  const sha = createHash("sha256");
  for (const [name, text] of [...files].sort(([left], [right]) => left < right ? -1 : left > right ? 1 : 0)) {
    sha.update(JSON.stringify([name.replaceAll("\\", "/"), Buffer.byteLength(text)]) + "\n");
    sha.update(text);
  }
  return sha.digest("hex");
}

test("received Layout serves only its exact prepared catalog roster and bytes", async () => {
  expect(new Ajv({ strict: true }).validate(fixtureSchema, fixture)).toBe(true);
  const base = resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!);
  mkdirSync(base, { recursive: true });
  const database = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const root = mkdtempSync(join(base, "layout-"));
      try {
        const profile = row.profile === "release" ? "release" : "prototype";
        const source = join(root, "source");
        const modules = join(root, "modules");
        const sourceExtensions = join(root, "source-extensions");
        const extensions = join(root, "extensions");
        const activation = join(root, "activation");
        const font = join(root, "font");
        const put = (path: string, text: string) => {
          mkdirSync(dirname(path), { recursive: true });
          writeFileSync(path, text);
        };
        const component = [[MODULE_BRIDGE_FILE, "layout bridge"]] as const;
        const support = [
          [join(PREVIEW2_VENDOR_RELATIVE, "shim.js"), "shim"],
          [join(MODULE_SHARD_DIRECTORY, "shared.js"), "shard"],
        ] as const;
        for (const target of [source, modules]) {
          for (const [name, text] of component) put(join(target, "layout", name), text);
          for (const [name, text] of support) put(join(target, name), text);
        }
        put(font, "font");
        const componentDigest = digest(component);
        const supportDigest = digest([...support, [FONT_ASSET, "font"]]);
        const sourceRow = {
          pluginId: "layout",
          artifactSha256: createHash("sha256").update(supportDigest + componentDigest).digest("hex"),
          sourceContentSha256: "a".repeat(64),
        };
        const instance = {
          ...sourceRow,
          pluginId: row.mutation === "foreign-roster" ? "foreign" : "layout",
          artifactSha256: componentDigest,
        };
        const sourceReceipt = nextActivationReceipt("layout", profile, [sourceRow], undefined, 1);
        publishActivationReceipt(activation, nextActivationReceipt("layout", row.mutation === "foreign-profile" ? "prototype" : profile, [instance], undefined, 1));
        if (row.mutation === "source-component") put(join(source, "layout", MODULE_BRIDGE_FILE), "replaced");
        if (row.mutation === "instance-component") put(join(modules, "layout", MODULE_BRIDGE_FILE), "replaced");
        if (row.mutation === "shared-byte") put(join(modules, MODULE_SHARD_DIRECTORY, "shared.js"), "replaced");
        if (row.mutation === "equal-extra-extensions") {
          put(join(sourceExtensions, "foreign.js"), "same");
          put(join(extensions, "foreign.js"), "same");
        }
        const controller = new AbortController();
        if (row.mutation === "cancelled") controller.abort();
        const result = await verifyPreparedServeInstanceV1(
          { variant: "layout", profile, modules, extensions, activation },
          { sourceModuleRoot: source, sourceExtensionsRoot: sourceExtensions, sourceReceipt, directoryName: id => id, fontAsset: font, signal: controller.signal },
          { variant: "layout", profile, pluginIds: new Set(["layout"]), extensions: "none" },
        ).then(() => true, () => false);
        const oracle = Boolean(database.query("select ?1 = 'none'").values(row.mutation)[0]![0]);
        expect(oracle, row.mutation).toBe(row.accepted);
        expect(result, row.mutation).toBe(oracle);
      } finally {
        rmSync(root, { recursive: true, force: true });
      }
    }
  } finally {
    database.close();
  }
});
