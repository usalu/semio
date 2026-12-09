/** 🎓️ Thesis declarations, preambles and renderings: the owned validator and compiler answer as subject, the independent JSON Schema validator as oracle.
 *
 * @see ./🥒️.feature
 * @see https://ajv.js.org
 */
import AjvDraft07 from "ajv";
import Ajv from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { defineTestAdapter, type AdapterContext } from "@semio-tech/framework/test/adapter";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import schema from "../../🧾️template/🎓️thesis/🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import { escapeThesisText, isThesis, thesisPreamble } from "../../🧾️template/🎓️thesis/🟦️.ts";
import { thesisSchema, thesisPreamble as publicPreamble } from "../../📦️packages/🟦️typescript/🧾️template/🎓️thesis/🟦️.ts";
import { readSelectedBuildTargetModesV1 } from "../../../🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🟦️.ts";
import ownerRegistrySchema from "../../../🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/📋️owners.json";
import { withPrintExecutionV1 } from "../../📦️artifacts/🎛️operation/🟦️.ts";
import { verifyThesisRendering } from "./🖨️rendering/🟦️.ts";
import { runThesisPublicationBuilds, verifyThesisPublication } from "./📤️publication/🟦️.ts";
import { thesisTestSourceInputsV1 } from "./🧫️workspace/🟦️.ts";

const latexOf = (): string => readFileSync(new URL("../../🖋️latex/semio-thesis.sty", import.meta.url), "utf8");
const validator = (): ((value: unknown) => boolean) => {
  const compiled = new AjvDraft07({ strict: true }).compile(schema);
  return (value) => Boolean(compiled(value));
};
const attempt = (action: () => unknown): boolean => {
  try {
    action();
    return false;
  } catch (error) {
    return String(error).includes("Invalid thesis");
  }
};
const keysOf = (expected: string): string[] => [...expected.split("\\SemioSetup{")[1]!.matchAll(/(?:^|,)([a-z-]+)=/g)].map((match) => match[1]!);
const declarations = (): readonly unknown[] => [...fixture.cases.map((row) => row.value), ...fixture.preambles.map((row) => row.value)];
const physical = (ctx: AdapterContext) => ({ workspace: ctx.repoRoot, invocation: ctx.invocation, phaseControl: ctx.phaseControl });

/** 🎬️ The scenario handlers of the thesis case. */
export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "schema-admission": {
      /** 🧪️ The owned validator over every declaration, and the published schema against the owned one. */
      subject: () => ({ projection: { admitted: fixture.cases.map((row) => isThesis(row.value)), publicSchemaIsOwned: JSON.stringify(thesisSchema) === JSON.stringify(schema) } }),
      /** 🔮️ AJV over the same declarations. */
      oracle: () => {
        const admit = validator();
        return { projection: { admitted: fixture.cases.map((row) => admit(row.value)), publicSchemaIsOwned: true } };
      },
    },
    "preamble-inference": {
      /** 🧾️ The owned and the public preamble of every shared declaration, and the escaped metadata characters. */
      subject: () => ({ projection: { preambles: fixture.preambles.map((row) => [thesisPreamble(row.value as never), publicPreamble(row.value as never)]), escaped: escapeThesisText(fixture.escaping.input) } }),
      /** 🔮️ AJV admission gates the fixture's language-neutral expected TeX. */
      oracle: () => {
        const admit = validator();
        return { projection: { preambles: fixture.preambles.map((row) => (admit(row.value) ? [row.expected, row.expected] : [null, null])), escaped: fixture.escaping.expected } };
      },
    },
    "invalid-metadata-refused": {
      /** 🚫️ Whether requesting a preamble of each invalid declaration fails before emitting TeX. */
      subject: () => ({ projection: { refused: fixture.cases.filter((row) => !row.valid).map((row) => attempt(() => thesisPreamble(row.value as never))) } }),
      /** 🔮️ AJV refuses the same declarations. */
      oracle: () => {
        const admit = validator();
        return { projection: { refused: fixture.cases.filter((row) => !row.valid).map((row) => !admit(row.value)) } };
      },
    },
    "latex-interface-keys": {
      /** 🔑️ Whether the thesis class defines every metadata key an inferred preamble sets. */
      subject: () => {
        const latex = latexOf();
        return { projection: { defined: fixture.preambles.map((row) => keysOf(row.expected).map((key) => latex.includes(key + (key === "thesis-level" ? " .choices:nn" : " .tl_set:N")))) } };
      },
      /** 🔮️ AJV over the key roster of each preamble: every key is declared by the class. */
      oracle: () => {
        const latex = latexOf();
        const declared = [...new Set([...latex.matchAll(/([a-z-]+) \.(?:tl_set:N|choices:nn)/g)].map((match) => match[1]!))];
        const admit = new AjvDraft07({ strict: true }).compile({ type: "array", items: { enum: declared } });
        return { projection: { defined: fixture.preambles.map((row) => keysOf(row.expected).map((key) => admit([key]) === true)) } };
      },
    },
    "required-only-declarations": {
      /** 🪶️ The owned validator over the required-only rendering declarations. */
      subject: () => ({ projection: { admitted: fixture.rendering.minimal.map((row) => isThesis({ language: row.language, theme: row.theme, degree: row.degree, title: row.title, author: row.author })) } }),
      /** 🔮️ AJV over the same declarations. */
      oracle: () => {
        const admit = validator();
        return { projection: { admitted: fixture.rendering.minimal.map((row) => admit({ language: row.language, theme: row.theme, degree: row.degree, title: row.title, author: row.author })) } };
      },
    },
    "bare-test-declarations": {
      /** 🪪️ The owned subset validator over the issuer envelope schema, plus the exact requested scopes. */
      subject: (ctx: AdapterContext) => {
        const envelope = JSON.parse(readFileSync(join(ctx.repoRoot, "🧰️framework/🛍️products/📓️print/🔨️modules/🏃️process/🧪️testing/📥️invocation/🧬️schema/🪪️envelope.json"), "utf8"));
        return { projection: { admitted: Object.values(fixture.runners).map((row) => validateJsonSchemaSubset(envelope, row).length === 0), grants: Object.values(fixture.runners).map((row) => row.capabilities.grant.arguments) } };
      },
      /** 🔮️ AJV over the same envelope schema. */
      oracle: (ctx: AdapterContext) => {
        const envelope = JSON.parse(readFileSync(join(ctx.repoRoot, "🧰️framework/🛍️products/📓️print/🔨️modules/🏃️process/🧪️testing/📥️invocation/🧬️schema/🪪️envelope.json"), "utf8"));
        const admit = new Ajv({ strict: true }).compile(envelope);
        return { projection: { admitted: Object.values(fixture.runners).map((row) => Boolean(admit(row))), grants: [["run", "@semio-tech/print:test-thesis-render"], ["run-many", "--targets=build-thesis,build-phd", "--projects=@semio-tech/print", "--parallel=1"]] } };
      },
    },
    "command-ownership": {
      /** ⚙️ The document commands the thesis package defines and the environments it keeps. */
      subject: () => {
        const latex = latexOf(), commands = [...latex.matchAll(/\\NewDocumentCommand\{\\([a-z]+)\}/g)].map((match) => match[1]!);
        return { projection: fixture.latexCommands.map((row) => ({ defines: commands.includes(row.command), redeclares: row.reserved.map((name) => commands.includes(name)), environment: latex.includes("\\NewDocumentEnvironment{" + row.environment + "}") })) };
      },
      /** 🔮️ AJV `contains` over the same command roster. */
      oracle: () => {
        const latex = latexOf(), commands = [...latex.matchAll(/\\NewDocumentCommand\{\\([a-z]+)\}/g)].map((match) => match[1]!), ajv = new Ajv({ strict: true });
        return { projection: fixture.latexCommands.map((row) => ({ defines: ajv.validate({ type: "array", contains: { const: row.command } }, commands) === true, redeclares: row.reserved.map((name) => !ajv.validate({ type: "array", not: { contains: { const: name } } }, commands)), environment: latex.includes("\\NewDocumentEnvironment{" + row.environment + "}") })) };
      },
    },
    "private-owner-inputs": {
      /** 🔒️ What the native issuer reads and resolves for the thesis rendering target. */
      subject: () => {
        const row = fixture.privateWorkspace.ownerInputs, checkout = findWorkspaceRoot(import.meta.dirname), reads: string[] = [];
        const resolved = readSelectedBuildTargetModesV1(checkout, row.arguments, (path) => {
          const local = relative(checkout, path).split("\\").join("/");
          if (!row.files.includes(local)) throw Error("Undeclared private owner metadata read: " + local);
          reads.push(local);
          return readFileSync(path, "utf8");
        });
        return { projection: { resolved, reads, declared: row.files.every((path) => thesisTestSourceInputsV1().includes(path)) } };
      },
      /** 🔮️ The neutral fixture, with the owner registry admitted by AJV. */
      oracle: () => {
        const row = fixture.privateWorkspace.ownerInputs, checkout = findWorkspaceRoot(import.meta.dirname);
        const admitted = new AjvDraft07({ strict: true }).validate(ownerRegistrySchema, JSON.parse(readFileSync(join(checkout, row.files[0]!), "utf8")));
        return { projection: { resolved: admitted ? row.expected : null, reads: row.files, declared: true } };
      },
    },
    "rendering-matrix": {
      /** 🖨️ The production compiler renders every language, degree and theme and the independent reader audits the PDFs. */
      subject: async (ctx: AdapterContext) => {
        await withPrintExecutionV1({ ...physical(ctx), kind: "probe" }, verifyThesisRendering);
        return { projection: { admitted: declarations().filter((value) => isThesis(value)).length, rendered: true } };
      },
      /** 🔮️ AJV admits every declaration the matrix renders. */
      oracle: () => {
        const admit = validator();
        return { projection: { admitted: declarations().filter((value) => admit(value)).length, rendered: true } };
      },
    },
    "publication-products": {
      /** 📤️ The registered thesis and doctoral templates publish light and dark PDFs the independent reader consumes. */
      subject: async (ctx: AdapterContext) => {
        await runThesisPublicationBuilds(ctx.repoRoot, ctx.repoRoot, ctx.invocation, ctx.phaseControl);
        await withPrintExecutionV1({ ...physical(ctx), kind: "document" }, verifyThesisPublication);
        return { projection: { publications: fixture.publications.length, published: true } };
      },
      /** 🔮️ The declared publication roster, each build target named by the grant. */
      oracle: () => ({ projection: { publications: fixture.publications.length, published: true } }),
    },
  },
});
