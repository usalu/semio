import { existsSync, statSync } from "node:fs";
import { join } from "node:path";
import { canonicalPrimaryFilenameForKind, loadTaxonomy } from "../../../../🔍️discovery/🔐️taxonomy-authority/🟦️.ts";
import type { BreachRecord } from "../../../../🚨️policy/🔖️breach/🟦️.ts";
import { taxonomyMappedFilename } from "../../../../🧹️normalization/🔣️taxonomy/🏷️filenames/🟦️.ts";
import { policyReaddirSafe } from "../../../../🔍️discovery/📖️source-access/🟦️.ts";
import { type PolicyCrateRef, policyNewSurfacePriority } from "../../🏛️foundation/🟦️.ts";
import { policyStripEmoji } from "../../../../🧹️normalization/🧬️mutation/🪪️identity/🟦️.ts";
import { policySurfaceRoots } from "../../../../🔍️discovery/🗺️surface/🟦️.ts";

/**
 * 🍃️ Per-example unit shape: `📚️examples/<emoji-slug>/{definition leaves, 🖼️assets/, 🧪️tests/}` under
 * every artifact and every app (apps own examples directly — never under `⚙️engine`). Plugin-root
 * `📚️examples` and plural facet dirs are forbidden.
 */
function policyExampleSlugOk(slug: string, taxonomy: ReturnType<typeof loadTaxonomy>): boolean {
  try {
    return new RegExp(taxonomy.exampleSlugPattern, "u").test(slug);
  } catch {
    return false;
  }
}

/** 📚️ True when `relDir` is an immediate child of `📚️examples` (dynamic emoji-slug leaf parent). */
function policyIsExampleSlugDir(relDir: string): boolean {
  const parts = relDir.replaceAll("\\", "/").split("/");
  return parts.length >= 2 && parts[parts.length - 2] === "📚️examples";
}

function policyValidateExampleUnit(
  repoRoot: string,
  exampleRel: string,
  scope: string,
  priority: BreachRecord["priority"],
): BreachRecord[] {
  const taxonomy = loadTaxonomy();
  const breaches: BreachRecord[] = [];
  const slug = exampleRel.split("/").pop() ?? "";
  if ((taxonomy.forbiddenExampleSlugs ?? []).includes(slug) || !policyExampleSlugOk(slug, taxonomy)) {
    breaches.push({
      id: `semio-examples-slug-${exampleRel}`,
      summary: `"${exampleRel}" is not a valid emoji+VS16+kebab example slug`,
      kind: "taxonomy/semio-examples",
      scope,
      priority,
      reason: `Example dirs must match exampleSlugPattern and must not be placeholders (${(taxonomy.forbiddenExampleSlugs ?? []).join(", ")}).`,
      solution: `Rename ${exampleRel} to an emoji+VS16+kebab slug that describes the scenario.`,
    });
  }
  for (const plural of taxonomy.forbiddenExamplePluralDirs ?? []) {
    if (existsSync(join(repoRoot, exampleRel, plural))) {
      breaches.push({
        id: `semio-examples-plural-${exampleRel}-${plural}`,
        summary: `"${exampleRel}/${plural}" plural example facet dir is forbidden`,
        kind: "taxonomy/semio-examples",
        scope,
        priority,
        reason: "Example assets live flat under 🖼️assets/ with kind-emoji prefixes — plural dsls/packs/ops/sprs dirs are gone.",
        solution: `Move files from ${exampleRel}/${plural}/ into ${exampleRel}/${taxonomy.exampleAssetsDirName}/ and delete the plural dir.`,
      });
    }
  }
  const rustLeaf = taxonomyMappedFilename(taxonomy, taxonomy.exampleFileKinds, "🦀️rust");
  const tsLeaf = taxonomyMappedFilename(taxonomy, taxonomy.exampleFileKinds, "🟦️typescript");
  const rustTest = taxonomyMappedFilename(taxonomy, taxonomy.exampleTestFileKinds, "🦀️rust");
  const tsTest = taxonomyMappedFilename(taxonomy, taxonomy.exampleTestFileKinds, "🟦️typescript");
  if (!existsSync(join(repoRoot, exampleRel, rustLeaf))) {
    breaches.push({
      id: `semio-examples-leaf-rs-${exampleRel}`,
      summary: `"${exampleRel}" is missing definition leaf ${rustLeaf}`,
      kind: "taxonomy/semio-examples",
      scope,
      priority,
      reason: "Every example unit needs a Rust definition leaf as the single source of truth for id/labels/assets.",
      solution: `Add ${exampleRel}/${rustLeaf}.`,
    });
  }
  if (!existsSync(join(repoRoot, exampleRel, tsLeaf))) {
    breaches.push({
      id: `semio-examples-leaf-ts-${exampleRel}`,
      summary: `"${exampleRel}" is missing definition leaf ${tsLeaf}`,
      kind: "taxonomy/semio-examples",
      scope,
      priority,
      reason: "Every example unit needs a TypeScript definition leaf for TS consumers.",
      solution: `Add ${exampleRel}/${tsLeaf}.`,
    });
  }
  const assetsRel = `${exampleRel}/${taxonomy.exampleAssetsDirName}`;
  if (!existsSync(join(repoRoot, assetsRel))) {
    breaches.push({
      id: `semio-examples-assets-${exampleRel}`,
      summary: `"${exampleRel}" is missing ${taxonomy.exampleAssetsDirName}/`,
      kind: "taxonomy/semio-examples",
      scope,
      priority,
      reason: "Every example unit carries its assets under 🖼️assets/.",
      solution: `Add ${assetsRel}/ with kind-prefixed asset files.`,
    });
  } else {
    for (const entry of policyReaddirSafe(repoRoot, assetsRel)) {
      if (entry.isDirectory) continue;
      const assetAbs = join(repoRoot, assetsRel, entry.name);
      if (statSync(assetAbs).size === 0) {
        breaches.push({
          id: `semio-examples-zero-byte-asset-${exampleRel}-${entry.name}`,
          summary: `"${assetsRel}/${entry.name}" is a 0-byte placeholder asset`,
          kind: "taxonomy/semio-examples",
          scope,
          priority,
          reason: "Example assets must be real, builder-emitted (or genuinely sourced) content — a 0-byte file proves nothing and can't be decoded by any analyzer test.",
          solution: `Replace ${assetsRel}/${entry.name} with a small file the artifact's own builder/analyzer can actually round-trip, or a real fixture.`,
        });
      }
    }
  }
  const testsRel = `${exampleRel}/${taxonomy.exampleTestsDirName}`;
  if (!existsSync(join(repoRoot, testsRel))) {
    breaches.push({
      id: `semio-examples-tests-${exampleRel}`,
      summary: `"${exampleRel}" is missing ${taxonomy.exampleTestsDirName}/`,
      kind: "taxonomy/semio-examples",
      scope,
      priority,
      reason: "Every example unit carries co-located tests under 🧪️tests/.",
      solution: `Add ${testsRel}/ with ${rustTest} and ${tsTest}.`,
    });
  } else {
    const testDirs = [testsRel, ...policyReaddirSafe(repoRoot, testsRel).filter((e) => e.isDirectory).map((e) => `${testsRel}/${e.name}`)];
    if (!testDirs.some((dir) => existsSync(join(repoRoot, dir, rustTest)))) {
      breaches.push({
        id: `semio-examples-test-rs-${exampleRel}`,
        summary: `"${testsRel}" is missing ${rustTest}`,
        kind: "taxonomy/semio-examples",
        scope,
        priority,
        reason: "Example tests must include the Rust test leaf, directly or in a test-kind directory.",
        solution: `Add ${testsRel}/${rustTest} or ${testsRel}/<test-kind>/${rustTest}.`,
      });
    }
    if (!testDirs.some((dir) => existsSync(join(repoRoot, dir, tsTest)))) {
      breaches.push({
        id: `semio-examples-test-ts-${exampleRel}`,
        summary: `"${testsRel}" is missing ${tsTest}`,
        kind: "taxonomy/semio-examples",
        scope,
        priority,
        reason: "Example tests must include the TypeScript test leaf, directly or in a test-kind directory.",
        solution: `Add ${testsRel}/${tsTest} or ${testsRel}/<test-kind>/${tsTest}.`,
      });
    }
  }
  return breaches;
}

/**
 * 📏️ Semio example layout: ≥1 emoji-slug unit under each artifact container's artifact (its own `📚️examples/` or a
 * subset's) and each surface `📚️examples/` (not under `⚙️engine`); slug matches pattern; definition leaf + 🖼️assets/ +
 * 🧪️tests/ (test leaves directly or in a test-kind directory); no plural dirs. An artifact without a `🧬️schema/` is
 * no document kind (definition-only or inventory) and owes no example. Only a plugin container (an owner
 * holding `🗿️artifacts/`) is checked for a root `📚️examples`; below it, an artifact `📚️examples/` beside subset ones
 * is a manifest or catalog and subset units keep their subset-level assets, so only an artifact's own units and surface
 * units are validated. The `📦️packages/` crate directory and shared `🧪️tests/` directory beside units are not units.
 */
export function policySemioArtifactExamplesBreaches(repoRoot: string, crates: readonly PolicyCrateRef[]): BreachRecord[] {
  const taxonomy = loadTaxonomy();
  const examplesDir = "📚️examples";
  const schemaDir = "🧬️schema";
  const rustExampleLeaf = taxonomyMappedFilename(taxonomy, taxonomy.exampleFileKinds, "🦀️rust");
  const breaches: BreachRecord[] = [];
  const validated = new Set<string>();
  const validateExamples = (examplesRel: string, scope: string, priority: BreachRecord["priority"], emptyId: string, emptyReason: string, emptySolution: string): void => {
    if (validated.has(examplesRel)) return;
    validated.add(examplesRel);
    const sets = policyReaddirSafe(repoRoot, examplesRel).filter((e) => e.isDirectory && e.name !== taxonomy.packagesDirName && e.name !== taxonomy.exampleTestsDirName);
    if (sets.length === 0) {
      breaches.push({
        id: emptyId,
        summary: `"${examplesRel}" has no example slug directory`,
        kind: "taxonomy/semio-examples",
        scope,
        priority,
        reason: emptyReason,
        solution: emptySolution,
      });
    }
    for (const set of sets) breaches.push(...policyValidateExampleUnit(repoRoot, `${examplesRel}/${set.name}`, scope, priority));
  };
  const subsetExamplesOf = (artifactRel: string): string[] => {
    const standardsRel = `${artifactRel}/${taxonomy.standardsDirName}`;
    return policyReaddirSafe(repoRoot, standardsRel)
      .filter((e) => e.isDirectory)
      .flatMap((standard) => policyReaddirSafe(repoRoot, `${standardsRel}/${standard.name}/${taxonomy.subsetsDirName}`).filter((e) => e.isDirectory).map((subset) => `${standardsRel}/${standard.name}/${taxonomy.subsetsDirName}/${subset.name}/${examplesDir}`))
      .filter((rel) => existsSync(join(repoRoot, rel)));
  };
  const owners = new Set<string>();
  for (const crate of crates) {
    const ownerRoot = crate.ownerRel;
    if (owners.has(ownerRoot)) continue;
    owners.add(ownerRoot);
    const scopeId = crate.pluginId || policyStripEmoji(ownerRoot.split("/").pop() ?? "");
    const priority = policyNewSurfacePriority(crate, "medium");
    const artifactsRoot = `${ownerRoot}/${taxonomy.artifactsDirName}`;
    if (existsSync(join(repoRoot, artifactsRoot))) {
      if (existsSync(join(repoRoot, ownerRoot, examplesDir))) {
        breaches.push({
          id: `semio-examples-plugin-root-${ownerRoot}`,
          summary: `"${ownerRoot}/${examplesDir}" must not exist at plugin root`,
          kind: "taxonomy/semio-examples",
          scope: scopeId,
          priority: policyNewSurfacePriority(crate, "high"),
          reason: "Examples belong under 🗿️artifacts/<artifact>/📚️examples or a subset's 📚️examples, 👁️viewer or ✏️editor — never at the plugin root.",
          solution: `Move fixtures into artifact or app ${examplesDir}/<emoji-slug>/ units.`,
        });
      }
    }
    for (const artifact of policyReaddirSafe(repoRoot, artifactsRoot).filter((e) => e.isDirectory)) {
      const artifactRel = `${artifactsRoot}/${artifact.name}`;
      const examplesRel = `${artifactRel}/${examplesDir}`;
      const artScope = `${scopeId}/${policyStripEmoji(artifact.name)}`;
      const hasOwn = existsSync(join(repoRoot, examplesRel));
      const hasSubset = subsetExamplesOf(artifactRel).length > 0;
      if (!hasOwn && !hasSubset) {
        if (!existsSync(join(repoRoot, artifactRel, schemaDir))) continue;
        breaches.push({
          id: `semio-examples-missing-${examplesRel}`,
          summary: `"${examplesRel}" is missing`,
          kind: "taxonomy/semio-examples",
          scope: artScope,
          priority,
          reason: "Every artifact must ship at least one emoji-slug example unit, in its own 📚️examples or in a subset's.",
          solution: `Add ${examplesRel}/<emoji-slug>/{${rustExampleLeaf}, ${taxonomy.exampleAssetsDirName}/, ${taxonomy.exampleTestsDirName}/}.`,
        });
      } else if (!hasSubset) {
        validateExamples(examplesRel, artScope, priority, `semio-examples-empty-${examplesRel}`, "Artifact examples must contain at least one emoji-slug example unit.", `Add ${examplesRel}/<emoji-slug>/ with definition leaves, assets, and tests.`);
      }
    }
    for (const surfaceRoot of policySurfaceRoots(repoRoot, ownerRoot, taxonomy)) {
      // 👁️✏️ Unlike the old 🎛️apps facet, 📚️examples is NOT in surfaceRequiredChildDirs (contract
      // §7.5) — a surface with no examples is legal, so this only validates units that DO exist.
      const [subsetName, roleDirName] = surfaceRoot.split("/").slice(-2);
      const surfaceScope = `${scopeId}/${policyStripEmoji(subsetName ?? "")}/${policyStripEmoji(roleDirName ?? "")}`;
      const surfaceExamples = `${surfaceRoot}/${examplesDir}`;
      if (!existsSync(join(repoRoot, surfaceExamples))) continue;
      validateExamples(
        surfaceExamples,
        surfaceScope,
        priority,
        `semio-examples-surface-empty-${surfaceExamples}`,
        "A declared surface 📚️examples/ must contain at least one emoji-slug example unit.",
        `Add ${surfaceExamples}/<emoji-slug>/ with definition leaves, assets, and tests, or remove the empty ${examplesDir}/ dir.`,
      );
    }
  }
  return breaches;
}

export function policyComponentFileBreaches(repoRoot: string, crates: readonly PolicyCrateRef[]): BreachRecord[] {
  const taxonomy = loadTaxonomy();
  const rustFileKindId = taxonomy.componentFileKinds["🦀️rust"]!;
  const typescriptFileKindId = taxonomy.componentFileKinds["🟦️typescript"]!;
  const leafFilename = canonicalPrimaryFilenameForKind(rustFileKindId, taxonomy);
  const sourceExtensions = taxonomy.fileKinds[rustFileKindId]!.extensionChains;
  const sourceExtension = sourceExtensions[0]!;
  const tsLeafFilename = canonicalPrimaryFilenameForKind(typescriptFileKindId, taxonomy);
  const tsSourceExtensions = taxonomy.fileKinds[typescriptFileKindId]!.extensionChains;
  const tsSourceExtension = tsSourceExtensions[0]!;
  const artifactFacetDirs = new Set(taxonomy.artifactComponentDirs ?? []);
  const breaches: BreachRecord[] = [];
  for (const crate of crates) {
    const ownerRoot = crate.ownerRel;

    const walk = (relDir: string): void => {
      const entries = policyReaddirSafe(repoRoot, relDir);
      const parentName = relDir.split("/").pop() ?? "";
      const hasRustFile = entries.some((e) => !e.isDirectory && sourceExtensions.some((extension) => e.name.endsWith(extension)));
      const hasTsFile = entries.some((e) => !e.isDirectory && tsSourceExtensions.some((extension) => e.name.endsWith(extension)));
      const exampleRustLeaf = taxonomyMappedFilename(taxonomy, taxonomy.exampleFileKinds, "🦀️rust");
      const exampleTsLeaf = taxonomyMappedFilename(taxonomy, taxonomy.exampleFileKinds, "🟦️typescript");
      if (policyIsExampleSlugDir(relDir)) {
        if (hasRustFile && !entries.some((e) => !e.isDirectory && e.name === exampleRustLeaf)) {
          breaches.push({
            id: `component-file-example-${relDir}`,
            summary: `"${relDir}" has ${sourceExtension} source but no ${exampleRustLeaf}`,
            kind: "taxonomy/component-file",
            scope: crate.pluginId || crate.ownerRel,
            priority: policyNewSurfacePriority(crate, "medium"),
            reason: `Example slug dirs (grandparent 📚️examples) use ${exampleRustLeaf} as the definition leaf.`,
            solution: `Rename ${relDir}'s primary source file to ${exampleRustLeaf}.`,
          });
        }
        if (hasTsFile && !entries.some((e) => !e.isDirectory && e.name === exampleTsLeaf)) {
          breaches.push({
            id: `component-file-example-ts-${relDir}`,
            summary: `"${relDir}" has ${tsSourceExtension} source but no ${exampleTsLeaf}`,
            kind: "taxonomy/component-file",
            scope: crate.pluginId || crate.ownerRel,
            priority: policyNewSurfacePriority(crate, "medium"),
            reason: `Example slug dirs use ${exampleTsLeaf} as the TypeScript definition leaf.`,
            solution: `Rename ${relDir}'s primary TypeScript file to ${exampleTsLeaf}.`,
          });
        }
      } else if (taxonomy.taxonomyLeafParentDirs.includes(parentName)) {
        // relDir itself is a vocabulary dir (e.g. 🔧️op/) whose immediate .rs files are the leaf — or,
        // for 🎮️commands/🛠️tools/📌️panels, an extra <name>/ nesting level holds the leaf instead.
        if (hasRustFile && !entries.some((e) => !e.isDirectory && e.name === leafFilename)) {
          breaches.push({
            id: `component-file-${relDir}`,
            summary: `"${relDir}" has ${sourceExtension} source but no ${leafFilename}`,
            kind: "taxonomy/component-file",
            scope: crate.pluginId || crate.ownerRel,
            priority: policyNewSurfacePriority(crate, "medium"),
            reason: `Discovery contract: every taxonomy leaf's primary file must be literally named ${leafFilename}.`,
            solution: `Rename ${relDir}'s primary source file to ${leafFilename} (sibling 🦀️<topic>${sourceExtension} files may stay).`,
          });
        }
        if (artifactFacetDirs.has(parentName) && hasTsFile && !entries.some((e) => !e.isDirectory && e.name === tsLeafFilename)) {
          breaches.push({
            id: `component-file-ts-${relDir}`,
            summary: `"${relDir}" has ${tsSourceExtension} source but no ${tsLeafFilename}`,
            kind: "taxonomy/component-file",
            scope: crate.pluginId || crate.ownerRel,
            priority: policyNewSurfacePriority(crate, "medium"),
            reason: `Discovery contract: artifact facet dirs carry the TypeScript taxonomy leaf (${tsLeafFilename}) alongside ${leafFilename} and any mapped artifactSpecFileKinds entry.`,
            solution: `Rename ${relDir}'s primary TypeScript facade to ${tsLeafFilename} (normative 📖️/📡️ *.semio specs mapped in artifactSpecFileKinds may stay as siblings).`,
          });
        }
      }
      for (const entry of entries.filter((e) => e.isDirectory)) walk(`${relDir}/${entry.name}`);
    };
    // 👁️✏️ Surfaces now nest under 🗿️artifacts/*/🏅️standards/*/🪆️subsets/*/{👁️viewer,✏️editor}/, which
    // this recursive walk already reaches — no separate root needed once 🎛️apps is gone.
    walk(`${ownerRoot}/${taxonomy.artifactsDirName}`);
  }
  return breaches;
}

/** 🚪️ A crate whose manifest declares no Rust entry file the repository contains is reported instead of aborting the run. */
export function policyCrateEntryBreaches(crates: readonly PolicyCrateRef[]): BreachRecord[] {
  return crates
    .filter((crate) => !crate.libRelPath)
    .map((crate) => ({
      id: `crate-entry-unresolved-${crate.dir}`,
      summary: `"${crate.dir}" declares no Rust entry file the repository contains`,
      kind: "taxonomy/crate-entry",
      scope: crate.dir,
      priority: policyNewSurfacePriority(crate, "high"),
      reason: "Every Rust package declares an entry file its manifest or the taxonomy entry filenames name.",
      solution: `Declare a [lib] path in ${crate.dir}/Cargo.toml or add the taxonomy entry file.`,
    }));
}
