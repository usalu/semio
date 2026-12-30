import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { applyZipLocalization } from "./ifc-zip-localization-overlay.mjs";
import { applyDescriptionLengthStatus } from "./ifc-description-length-status-overlay.mjs";
import vector from "./ifc-description-length-status.json";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const original = await readFile(resolve(root, "app.ts"), "utf8");
const zip = await readFile(resolve(root, "ifc-zip.ts"), "utf8");
const patch = await readFile(new URL("./ifc-earlier-description-shell.patch", import.meta.url), "utf8");
const section = patch.split(/(?=^--- a\/)/mu).find(part => part.split("\n")[0]?.endsWith("/app.ts"));
if (!section) throw Error("missing Description app patch");
const diff = createRequire(import.meta.url)("diff");
const description = diff.applyPatch(original, section);
if (typeof description !== "string") throw Error("Description patch mismatch");
const combined = diff.applyPatch(applyZipLocalization(zip, original).app, diff.createPatch("app.ts", original, description));
if (typeof combined !== "string") throw Error("combined preimage mismatch");
const candidate = process.env.IFC_DESCRIPTION_STATUS_BASELINE === "1" ? combined : applyDescriptionLengthStatus(combined);
const start = candidate.indexOf('if (signal.aborted) setStatus("cancelled");');
const last = 'else setStatus("error", failure instanceof Error ? failure.message : String(failure));';
const end = candidate.indexOf(last, start);
if (start < 0 || end < 0) throw Error("status branch anchor missing");
const chain = candidate.slice(start, end + last.length);
const run = new Function("failure", "locale", 'const signal = {aborted:false}, kind = "applying"; class InvalidIfcEncoding extends Error {} class IfcZipError extends Error {} let output; const setStatus = (key, detail = "") => { output = {key, detail}; }; ' + chain + '; return output;');
for (const row of vector.cases) test("Description STEP length status in " + row.locale, () => {
  expect(run(new Error(vector.error), row.locale)).toEqual({ key: "error", detail: row.detail });
});
test("other reason handling is unchanged", () => {
  expect(run(new Error(vector.otherCode), "de")).toEqual({ key: vector.otherStatus, detail: "" });
  expect(run(new Error("unrelated"), "en")).toEqual({ key: "error", detail: "unrelated" });
  expect(createHash("sha256").update(combined).digest("hex")).toBe("6c43ec68cd2bcf658c522f488e0b5a96f8d2c6e9cee35f3ad06770a77cac9822");
});
