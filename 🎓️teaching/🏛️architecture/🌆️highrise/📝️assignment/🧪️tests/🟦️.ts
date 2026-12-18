import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { cross, range, sort } from "d3-array";
import Ajv2020 from "ajv/dist/2020";
import { evaluate } from "mathjs";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";

const fixture: any = JSON.parse(readFileSync(fileURLToPath(new URL("./🧫️cases.json", import.meta.url)), "utf8"));
const workspaceRoot = new URL("../../../../../", import.meta.url);
const sourceRoot = new URL("../", import.meta.url);
const read = (name: string): string => readFileSync(fileURLToPath(new URL(name, sourceRoot)), "utf8");
type Configuration = { variant: number; heatingDemand: number; coolingLoad: number };
type Segment = { storeys: [number, number]; x: [number, number]; y: [number, number]; evaluated: boolean };

/** 🧮 Counts the submitted images and files from the fixture or with mathjs. */
function composition(useOracle: boolean): unknown {
  const variants = fixture.variants.length, views = fixture.views.length;
  return useOracle
    ? { images: evaluate("2 + v + w", { v: variants, w: views }), workbooks: evaluate("v", { v: variants }), files: evaluate("1 + 2 + v + w + v + 1", { v: variants, w: views }) }
    : { images: 2 + variants + views, workbooks: variants, files: 1 + 2 + variants + views + variants + 1 };
}

/** 🏆 Selects the Pareto-optimal variants by pairwise dominance or by an independent D3 sort-and-sweep. */
function pareto(useOracle: boolean): number[] {
  const rows = fixture.pareto.configurations as Configuration[];
  if (!useOracle) return rows.filter(row => !rows.some(other => other !== row && other.heatingDemand <= row.heatingDemand && other.coolingLoad <= row.coolingLoad && (other.heatingDemand < row.heatingDemand || other.coolingLoad < row.coolingLoad))).map(row => row.variant).sort((a, b) => a - b);
  let best = Infinity, previous: Configuration | undefined;
  const front: number[] = [];
  for (const row of sort(rows, (a, b) => a.heatingDemand - b.heatingDemand || a.coolingLoad - b.coolingLoad)) {
    if (row.coolingLoad < best || (previous && row.heatingDemand === previous.heatingDemand && row.coolingLoad === previous.coolingLoad && front.includes(previous.variant))) front.push(row.variant);
    best = Math.min(best, row.coolingLoad);
    previous = row;
  }
  return sort(front);
}

/** 🏢 Counts the modules of the cover tower from its TikZ source or with D3 ranges over the fixture segments. */
function tower(useOracle: boolean): unknown {
  const span = ([from, to]: [number, number]): number => to - from + 1;
  const segments: Segment[] = useOracle ? fixture.tower.segments : [...read(fixture.tower.drawing).matchAll(/\\HighriseSegment\{(\d+)\}\{(\d+)\}\{(\d+)\}\{(\d+)\}\{(\d+)\}\{(\d+)\}\{([\w-]+)\}/g)].map(match => {
    const [z0, z1, x0, x1, y0, y1] = match.slice(1, 7).map(Number);
    return { storeys: [z0!, z1!], x: [x0!, x1!], y: [y0!, y1!], evaluated: match[7] === "semio-primary" };
  });
  const count = (segment: Segment): number => useOracle
    ? cross(range(segment.storeys[0], segment.storeys[1] + 1), range(segment.x[0], segment.x[1] + 1), range(segment.y[0], segment.y[1] + 1)).length
    : span(segment.storeys) * span(segment.x) * span(segment.y);
  return { segments, modules: segments.reduce((sum, segment) => sum + count(segment), 0), lowerSegmentModules: count(segments.find(segment => segment.evaluated)!) };
}

/** 📦 Expands the individual submission into the image and workbook file names. */
function submission(useOracle: boolean): unknown {
  const fixed = ["Nachname_Hochhaus_SchnittAxo.png", "Nachname_Hochhaus_AxoAggregation.png"];
  const variant = (extension: string): string[] => useOracle
    ? cross(["Nachname_Hochhaus_Variante"], fixture.variants as number[], ["." + extension]).map(parts => parts.join(""))
    : fixture.variants.map((index: number) => `Nachname_Hochhaus_Variante${index}.${extension}`);
  const views = useOracle ? cross(["Nachname_Ansicht"], fixture.views as string[]).map(parts => parts.join("") + ".png") : fixture.views.map((view: string) => `Nachname_Ansicht${view}.png`);
  const rows = fixture.submission.rows as { format: string; count: number; files: string[] }[];
  return {
    images: [...fixed, ...variant("png"), ...views],
    workbooks: variant("xlsx"),
    files: useOracle ? evaluate("sum(counts)", { counts: rows.map(row => row.count) }) : rows.reduce((sum, row) => sum + row.count, 0),
  };
}

/** 🌐 Verifies both languages present the same assignment with the same tables, files and cover drawing. */
function languages(): unknown {
  const shapes = fixture.languages.map((language: "en" | "de") => {
    assert.equal(read(language + ".tex"), `\\documentclass[theme=light,language=${language}]{assignment}\n\\input{${language}.content.tex}\n`);
    const content = read(language + ".content.tex"), contract = fixture.content[language];
    assert.equal(content.match(/\\title\{([^}]+)\}/)?.[1], contract.title);
    assert.deepEqual([...content.matchAll(/\\footerlogos\{([^}]+)\}/g)].map(match => match[1]), fixture.footerLogos);
    assert.ok(content.indexOf("\\input{" + fixture.tower.drawing + "}") < content.indexOf("\\SemioAssignmentSetup{"));
    assert.ok(content.indexOf("\\footerlogos{") < content.indexOf("\\begin{document}") && content.includes("\\begin{document}\n\\makeassignmentcover\n") && !content.includes("\\maketitle"));
    const setup = content.match(/\\SemioAssignmentSetup\{(.*)\}\n/)?.[1] ?? "";
    assert.ok(setup.includes("cover-content={" + fixture.cover.content + "}") && setup.includes("logo={" + fixture.cover.logo + "}") && !setup.includes("cover-image="));
    assert.equal((content.match(/\\SemioAssignmentCoverFact\{/g) ?? []).length, fixture.cover.facts);
    assert.deepEqual([...content.matchAll(/\\SemioAssignmentCoverPartner\{(\w+)\}/g)].map(match => match[1]), fixture.cover.partners);
    assert.deepEqual([...content.matchAll(/\\(?:sub)?section\{([^}]+)\}/g)].map(match => match[1]), contract.headings);
    const tables = [...content.matchAll(/\\begin\{Table\}\[title=([^,\]]+)[^\]]*\]\s*\\begin\{SemioTable\}\{([^}]+)\}([\s\S]*?)\\end\{SemioTable\}\s*\\end\{Table\}/g)];
    assert.deepEqual(tables.map(table => table[1]), contract.tables);
    for (const table of tables) assert.ok(Math.abs(table[2]!.split(",").reduce((sum, value) => sum + Number(value), 0) - 1) < 1e-9);
    assert.equal((content.match(new RegExp(contract.date.replaceAll(".", "\\."), "g")) ?? []).length >= 3, true);
    const monospace = new Set([...content.matchAll(/\\texttt\{([^}]+)\}/g)].map(match => match[1]!.replaceAll("\\_", "_")));
    for (const file of [fixture.submission.archive, ...fixture.submission.rows.flatMap((row: { files: string[] }) => row.files)]) assert.ok(monospace.has(file), language + " " + file);
    const workflow = [...tables[0]![3]!.matchAll(/\\SemioTableRow\{([A-Z]) & (dMA|NGS) &/g)].map(match => match[1]! + match[2]!);
    assert.deepEqual(workflow, fixture.parts.map((part: { id: string; subject: string }) => part.id + part.subject));
    const balance = tables[2]![3]!.match(/\\SemioTableHeaderRow\{[^&]+((?:& [^&}]+)+)\}/)?.[1]?.split("&").slice(1).map(cell => Number(cell.match(/(\d+)\s*$/)?.[1]));
    assert.deepEqual(balance, fixture.variants);
    assert.equal(/\\(?:qty|SI|enquote)\b/.test(content), false);
    return tables.map(table => (table[3]!.match(/\\SemioTable(?:Header)?Row\{/g) ?? []).length);
  });
  assert.deepEqual(shapes[0], shapes[1]);
  assert.deepEqual(shapes[0], fixture.tableRows);
  return { rows: shapes[0] };
}

/** 🏛 Verifies the authored leaf, its course publication and its build targets. */
export function verifyHighriseOwnership(): unknown {
  const contract = fixture.ownership, leaf = new URL(contract.sourceRoot + "/", workspaceRoot);
  assert.deepEqual(readdirSync(leaf).filter(name => !name.startsWith("🧪️")).sort(), [...contract.files].sort());
  for (const image of [fixture.cover.logo, fixture.cover.logo.replace(".png", "-dark.png")]) {
    const bytes = readFileSync(new URL(image, leaf));
    assert.deepEqual([...bytes.subarray(0, 8)], [137, 80, 78, 71, 13, 10, 26, 10]);
    assert.ok(bytes.length < 512 * 1024);
  }
  const course = JSON.parse(readFileSync(new URL("🎓️teaching/🏛️architecture/📚️course/🔣️.json", workspaceRoot), "utf8"));
  const assignment = course.assignments.find((entry: { id: string }) => entry.id === contract.assignment);
  assert.equal(assignment.topic, contract.topic);
  assert.equal(course.topics.filter((entry: { id: string }) => entry.id === contract.topic).length, 1);
  assert.deepEqual(assignment.documents, contract.documents);
  const project = JSON.parse(readFileSync(new URL("🎓️teaching/🏛️architecture/📚️course/📦️packages/🟦️typescript/📋️project.json", workspaceRoot), "utf8"));
  for (const language of fixture.languages) {
    const producer = contract.documents[language].producer, target = producer.split(":")[1];
    assert.equal(project.targets[target].options.command, "repo ./📜️script.ts " + target);
    for (const consumer of ["dev", "dev-site", "build"]) assert.ok(project.targets[consumer].dependsOn.includes(producer));
  }
  assert.ok(project.namedInputs.assignment.includes("{workspaceRoot}/" + contract.sourceRoot + "/**/*"));
  return { sourceRoot: contract.sourceRoot, files: contract.files, assignment: assignment.id, topic: assignment.topic, documents: assignment.documents };
}

/** 🧪 Runs semantic and source contracts of the high-rise assignment without starting a TeX compiler. */
export function verifyHighriseAssignmentContentV1(): void {
  const validate = new Ajv2020({ allErrors: true }).compile<typeof fixture>(JSON.parse(readFileSync(new URL("./🧬️cases.schema.json", import.meta.url), "utf8")));
  assert.ok(validate(fixture), JSON.stringify(validate.errors));
  for (const mutate of [
    (entry: any) => { entry.version = 2; },
    (entry: any) => { entry.languages = ["de"]; },
    (entry: any) => { entry.parts[0].format = "group"; },
    (entry: any) => { entry.views[0] = "Nordost"; },
    (entry: any) => { entry.submission.rows[0].format = "DOCX"; },
    (entry: any) => { entry.tower.drawing = "cover.jpg"; },
    (entry: any) => { entry.ownership.topic = "energy"; },
    (entry: any) => { delete entry.content.en; },
  ]) {
    const invalid = structuredClone(fixture);
    mutate(invalid);
    assert.equal(validate(invalid), false);
  }
  assert.deepEqual(composition(false), composition(true));
  const counts = composition(false) as Record<string, number>;
  assert.deepEqual([counts.images, counts.files], [fixture.submission.images, fixture.submission.files]);
  assert.deepEqual(pareto(false), pareto(true));
  assert.deepEqual(pareto(false), fixture.pareto.optimal);
  assert.deepEqual(tower(false), tower(true));
  assert.deepEqual(tower(false), { segments: fixture.tower.segments, modules: fixture.tower.modules, lowerSegmentModules: fixture.tower.lowerSegmentModules });
  assert.deepEqual(submission(false), submission(true));
  const expanded = submission(false) as { images: string[]; workbooks: string[]; files: number };
  assert.equal(expanded.images.length, fixture.submission.images);
  assert.equal(expanded.files, fixture.submission.files);
  languages();
  verifyHighriseOwnership();
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    composition: { oracle: () => ({ projection: composition(true) }), subject: () => ({ projection: composition(false) }) },
    pareto: { oracle: () => ({ projection: { optimal: pareto(true) } }), subject: () => ({ projection: { optimal: pareto(false) } }) },
    tower: { oracle: () => ({ projection: tower(true) }), subject: () => ({ projection: tower(false) }) },
    submission: { oracle: () => ({ projection: submission(true) }), subject: () => ({ projection: submission(false) }) },
    languages: { oracle: () => ({ projection: { rows: fixture.tableRows } }), subject: () => ({ projection: languages() }) },
    courseOwnership: {
      oracle: () => ({ projection: { sourceRoot: fixture.ownership.sourceRoot, files: fixture.ownership.files, assignment: fixture.ownership.assignment, topic: fixture.ownership.topic, documents: fixture.ownership.documents } }),
      subject: () => ({ projection: verifyHighriseOwnership() }),
    },
  },
});
