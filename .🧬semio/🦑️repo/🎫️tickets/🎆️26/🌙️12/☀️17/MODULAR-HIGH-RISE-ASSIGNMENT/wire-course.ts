import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const course = process.argv[2]!;
const edit = (path: string, change: (text: string) => string): void => {
  const file = join(course, path), before = readFileSync(file, "utf8"), after = change(before);
  if (after === before) throw Error("No change: " + path);
  writeFileSync(file, after);
};
const once = (text: string, from: string, to: string): string => {
  if (text.split(from).length !== 2) throw Error("Anchor not unique: " + from.slice(0, 80));
  return text.replace(from, to);
};

edit("📦️packages/🟦️typescript/📋️project.json", text => {
  const json = JSON.parse(text);
  for (const [name, inputs] of Object.entries<any>(json.namedInputs)) {
    const at = inputs.indexOf("{workspaceRoot}/🎓️teaching/🏛️architecture/🏙️typology/📝️assignment/**/*");
    if (at >= 0) inputs.splice(at + 1, 0, "{workspaceRoot}/🎓️teaching/🏛️architecture/🌆️highrise/📝️assignment/**/*");
  }
  for (const target of Object.values<any>(json.targets)) {
    const at = target.dependsOn?.indexOf("@teaching/architecture-course:build-typology-de") ?? -1;
    if (at >= 0) target.dependsOn.splice(at + 1, 0, "@teaching/architecture-course:build-highrise-en", "@teaching/architecture-course:build-highrise-de");
  }
  const targets: Record<string, unknown> = {};
  for (const [name, target] of Object.entries<any>(json.targets)) {
    targets[name] = target;
    if (name === "build-typology-de") for (const language of ["en", "de"]) targets["build-highrise-" + language] = JSON.parse(JSON.stringify(json.targets["build-typology-" + language]).replaceAll("typology", "highrise"));
  }
  json.targets = targets;
  return JSON.stringify(json, null, 2) + "\n";
});

edit("🔣️.json", text => {
  const json = JSON.parse(text), at = json.assignments.findIndex((row: { id: string }) => row.id === "typology");
  json.assignments.splice(at + 1, 0, {
    id: "highrise", topic: "parametric", emoji: "🌆",
    title: { en: "Assignment 2: Parametric Design of a Modular High-Rise", de: "Aufgabe 2: Parametrischer Entwurf eines modularen Hochhauses" },
    description: {
      en: "Aggregate the façade modules of Assignment 1 into an own high-rise in Grasshopper, generate three façade variants and compare heating demand and cooling load of the lower segment.",
      de: "Aggregiere die Fassadenmodule aus Aufgabe 1 in Grasshopper zu einem eigenen Hochhaus, erzeuge drei Fassadenvarianten und vergleiche Heizwärmebedarf und Kühllast des unteren Segments.",
    },
    documents: Object.fromEntries(["en", "de"].map(language => [language, { namespace: "course", id: "architecture-parametric-highrise-" + language, producer: "@teaching/architecture-course:build-highrise-" + language, file: "architecture-parametric-highrise-" + language + ".pdf" }])),
  });
  return JSON.stringify(json, null, 2) + "\n";
});

edit("🏗️builder/📖️assignments/🟦️.ts", text => once(text, `"schema-e-b-2-qh.png"], resources: [],\n  },\n`, `"schema-e-b-2-qh.png"], resources: [],\n  },\n  highrise: {\n    sourceRoot: "🎓️teaching/🏛️architecture/🌆️highrise/📝️assignment", sources: ["tower.tex", "logo-luh.png", "logo-luh-dark.png"], resources: [],\n  },\n`));

edit("📦️packages/🟦️typescript/📜️script.ts", text => once(text, `.register("build-typology-de", buildAssignmentScript("typology", "de"))`, `.register("build-typology-de", buildAssignmentScript("typology", "de")).register("build-highrise-en", buildAssignmentScript("highrise", "en")).register("build-highrise-de", buildAssignmentScript("highrise", "de"))`));
