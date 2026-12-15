import { pathEmojiStatuteFindings } from "../../../../../../📦️packages/🟦️typescript/🪪️identity/🛣️path/🟦️.ts";
import { leadingEmojiIdentity } from "../../../../../../📦️packages/🟦️typescript/🪪️identity/🧩️grapheme/🟦️.ts";
import { basename, dirname } from "node:path";
import type { Taxonomy } from "../📑️taxonomy-document/🟦️.ts";
import { pathBudgetFitsWithReserve } from "../📏️path-budget/🟦️.ts";
import { canonicalSemanticDirectoryName } from "../📂️semantic-directory-kinds/🟦️.ts";
import { canonicalFilenameForKind, loadTaxonomy, semanticDirectoryKindId } from "../🔐️taxonomy-authority/🟦️.ts";
import { mutationCatalogSourceOwner, mutationOwnerRelativePath } from "../🪪️mutation-owner-identity/🟦️.ts";

/** 📄️ Filesystem-independent facts for a primary owner leaf. */
export interface SemanticOwnedPrimaryFileProjectionFacts {
  readonly ownerPath: string;
  readonly ownerFixedDirectoryContractIds: readonly string[];
  readonly sourcePath: string;
  readonly sourceFileKindId: string;
}

/** 📑️ A direct physical-leaf projection that does not depend on ticket lifecycle. */
export interface SemanticOwnedPrimaryFileProjectionAuthority {
  readonly contractId: "ticket-document-primary-markdown-v1";
  readonly ownerPath: string;
  readonly sourcePath: string;
  readonly destinationPath?: string;
  readonly disposition: "project" | "unclaimed";
  readonly problems: readonly string[];
}

/** 📉️ Drops the exact ticket document convention only under its registered semantic owner. */
export function semanticOwnedPrimaryFileProjectionAuthority(facts: SemanticOwnedPrimaryFileProjectionFacts, taxonomy: Taxonomy = loadTaxonomy()): SemanticOwnedPrimaryFileProjectionAuthority {
  const contractId = "ticket-document-primary-markdown-v1" as const;
  const contract = taxonomy.semanticOwnedFileProjectionContracts[contractId];
  if (!contract || contract.contractKind !== "owner-primary-file") throw new Error("The ticket document primary leaf projection contract is required.");
  const core = { contractId, ownerPath: facts.ownerPath, sourcePath: facts.sourcePath };
  const claimed = facts.ownerFixedDirectoryContractIds.includes(contract.ownerFixedDirectoryContractId)
    && dirname(facts.sourcePath) === facts.ownerPath
    && basename(facts.sourcePath) === contract.sourceFilename
    && facts.sourceFileKindId === contract.sourceFileKindId;
  if (!claimed) return { ...core, disposition: "unclaimed", problems: [] };
  return { ...core, destinationPath: `${facts.ownerPath}/${contract.destinationFilename}`, disposition: "project", problems: [] };
}

/** 🪫️ Resolves an empty-facet marker only through a complete registered semantic owner chain. */
export function semanticArtifactEmptyFacetProjectionAuthority(facts: Readonly<{ sourcePath: string; sourceFileKindId: string }>, taxonomy: Taxonomy = loadTaxonomy()): Readonly<{ contractId: "artifact-empty-facet-primary-markdown-v1"; sourcePath: string; ownerForm?: string; destinationPath?: string; disposition: "project" | "unclaimed" }> {
  const contractId = "artifact-empty-facet-primary-markdown-v1" as const;
  const contract = taxonomy.semanticOwnedFileProjectionContracts[contractId];
  if (!contract || contract.contractKind !== "semantic-facet-primary-file") throw new Error("The artifact empty-facet primary-leaf contract is required.");
  const core = { contractId, sourcePath: facts.sourcePath };
  const kindId = taxonomy[contract.fileKindAuthority];
  const segments = facts.sourcePath.split("/");
  if (segments.some((segment) => !segment || segment === "." || segment === ".." || /[\\\0]/u.test(segment)) || !facts.sourcePath.startsWith(`${contract.sourceRoot}/`) || basename(facts.sourcePath) !== contract.sourceFilename || facts.sourceFileKindId !== kindId) return { ...core, disposition: "unclaimed" };
  const owners = dirname(facts.sourcePath).slice(contract.sourceRoot.length + 1).split("/");
  const matches = Object.entries(contract.ownerPathPatterns).filter(([, pattern]) => {
    const expected = pattern.split("/");
    if (expected.length !== owners.length) return false;
    let parentKindId = "plugins";
    return expected.every((segment, index) => {
      const name = owners[index]!;
      const kind = semanticDirectoryKindId(name, taxonomy, { parentKindId });
      if (!kind) return false;
      parentKindId = kind;
      const capture = /^\{([a-zA-Z]+)\}$/u.exec(segment)?.[1];
      if (!capture) return canonicalSemanticDirectoryName(name, taxonomy) === segment;
      const rule = contract.directoryCaptures[capture];
      return rule !== undefined && rule.kindIds.includes(kind) && (!rule.names || rule.names.includes(canonicalSemanticDirectoryName(name, taxonomy)));
    });
  });
  if (matches.length !== 1) return { ...core, disposition: "unclaimed" };
  return { ...core, ownerForm: matches[0]![0], destinationPath: `${dirname(facts.sourcePath)}/${canonicalFilenameForKind(kindId, taxonomy)}`, disposition: "project" };
}

/** 📚️ One exact physical scenario registration owned by a MutationCatalog vector. */
export interface SemanticProjectionScenarioRegistration {
  readonly id: string;
  readonly directoryName: string;
}

/** 🦠️ One independent physical vector registration; it is not a runtime-kind declaration. */
export interface SemanticProjectionVectorRegistration {
  readonly mutationId: string;
  readonly sourceMutationDirectoryName: string;
  readonly mutationDirectoryName: string;
  readonly scenarios: readonly SemanticProjectionScenarioRegistration[];
}

/** 📖️ One owner-local catalog whose physical and canonical vector identities are validated together. */
export interface SemanticProjectionCatalogRegistration {
  readonly ownerPath: string;
  readonly catalogId: string;
  readonly vectors: readonly SemanticProjectionVectorRegistration[];
}

/** 🧾️ Validates strict source/canonical identities, ownership, collisions, and path budgets. */
export function semanticProjectionCatalogProblems(registrations: readonly SemanticProjectionCatalogRegistration[], taxonomy: Taxonomy = loadTaxonomy()): string[] {
  const problems: string[] = [];
  const destinationOwners = new Set<string>();
  for (const [catalogIndex, catalog] of registrations.entries()) {
    const scope = `catalogs[${catalogIndex}]`;
    if (!catalog.ownerPath || !catalog.catalogId) problems.push(`${scope} must declare ownerPath and catalogId.`);
    const profile = catalog.ownerPath.match(/^(.*)\/🏅️standards\/🔖️([^/]+)\/🪆️subsets\/✳️([^/]+)$/u);
    if (!profile) problems.push(`${scope}.ownerPath is not an exact artifact standard/subset owner.`);
    const sourceTuples = new Set<string>();
    const canonicalTuples = new Set<string>();
    for (const [vectorIndex, vector] of catalog.vectors.entries()) {
      const vectorScope = `${scope}.vectors[${vectorIndex}]`;
      const keys = Object.keys(vector).sort().join("\0");
      if (keys !== ["mutationDirectoryName", "mutationId", "scenarios", "sourceMutationDirectoryName"].sort().join("\0")) problems.push(`${vectorScope} must contain exactly mutationId, sourceMutationDirectoryName, mutationDirectoryName, and scenarios.`);
      const mutationId = typeof vector.mutationId === "string" ? vector.mutationId : "";
      const sourceMutationDirectoryName = typeof vector.sourceMutationDirectoryName === "string" ? vector.sourceMutationDirectoryName : "";
      const mutationDirectoryName = typeof vector.mutationDirectoryName === "string" ? vector.mutationDirectoryName : "";
      for (const [field, value] of Object.entries({ mutationId, sourceMutationDirectoryName, mutationDirectoryName })) if (!value || value !== value.normalize("NFC") || /[\\/]/u.test(value)) problems.push(`${vectorScope}.${field} must be one non-empty NFC basename.`);
      if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(mutationId)) problems.push(`${vectorScope}.mutationId must be kebab-case.`);
      const sourceOwner = mutationCatalogSourceOwner(catalog.ownerPath, taxonomy);
      if (sourceOwner === null) problems.push(`${vectorScope} has invalid explicit catalog source ownership.`);
      const mutationRoot = `${sourceOwner ?? catalog.ownerPath}/🧬️schema/🧬️mutations`;
      const grouped = Object.hasOwn(taxonomy.mutationDomainOwners, mutationRoot);
      const registeredOwner = grouped ? mutationOwnerRelativePath(mutationRoot, mutationId, taxonomy) : null;
      const canonical = grouped ? registeredOwner ?? mutationDirectoryName : mutationDirectoryName;
      if (grouped) {
        if (!registeredOwner || registeredOwner.split("/").at(-1) !== sourceMutationDirectoryName || registeredOwner.split("/").at(-1) !== mutationDirectoryName) problems.push(`${vectorScope} has no exact registered domain-operation owner for mutationId.`);
      } else {
        if ((sourceMutationDirectoryName.match(/[a-z0-9][a-z0-9-]*$/u)?.[0] ?? "") !== mutationId) problems.push(`${vectorScope}.sourceMutationDirectoryName must render mutationId.`);
        if ((mutationDirectoryName.match(/[a-z0-9][a-z0-9-]*$/u)?.[0] ?? "") !== mutationId) problems.push(`${vectorScope}.mutationDirectoryName must render mutationId.`);
        for (const [field, name] of Object.entries({ sourceMutationDirectoryName, mutationDirectoryName })) if (leadingEmojiIdentity(name).rest === name || pathEmojiStatuteFindings([{ path: name, nodeKind: "directory" }], taxonomy.pathEmojiPolicy.genericEmojiIdentities).length > 0) problems.push(`${vectorScope}.${field} must be one canonical physical mutation identity.`);
      }
      if (!Array.isArray(vector.scenarios) || vector.scenarios.length === 0) problems.push(`${vectorScope}.scenarios must be non-empty.`);
      const scenarioIds = new Set<string>();
      const scenarioDirectories = new Set<string>();
      for (const [scenarioIndex, scenario] of (vector.scenarios ?? []).entries()) {
        const scenarioScope = `${vectorScope}.scenarios[${scenarioIndex}]`;
        if (Object.keys(scenario).sort().join("\0") !== ["directoryName", "id"].join("\0")) problems.push(`${scenarioScope} must contain exactly id and directoryName.`);
        const physicalScenarioId = leadingEmojiIdentity(scenario.directoryName).rest;
        if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(scenario.id)) problems.push(`${scenarioScope}.id must be one kebab-case logical identity.`);
        if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(physicalScenarioId) || physicalScenarioId === scenario.directoryName || scenario.directoryName !== scenario.directoryName.normalize("NFC") || /[\\/]/u.test(scenario.directoryName) || pathEmojiStatuteFindings([{ path: scenario.directoryName, nodeKind: "directory" }], taxonomy.pathEmojiPolicy.genericEmojiIdentities).length > 0) problems.push(`${scenarioScope}.directoryName must be one canonical NFC physical test-case identity.`);
        if (scenarioIds.has(scenario.id)) problems.push(`${scenarioScope}.id duplicates one logical scenario identity.`);
        scenarioIds.add(scenario.id);
        const scenarioDirectoryKey = scenario.directoryName.replaceAll("\uFE0F", "").toLocaleLowerCase("und");
        if (scenarioDirectories.has(scenarioDirectoryKey)) problems.push(`${scenarioScope}.directoryName duplicates one physical scenario identity.`);
        scenarioDirectories.add(scenarioDirectoryKey);
        const sourceTuple = `${mutationId}\0${sourceMutationDirectoryName}\0${scenario.id}`;
        const canonicalTuple = `${mutationId}\0${canonical}\0${scenario.id}`;
        if (sourceTuples.has(sourceTuple)) problems.push(`${scenarioScope} duplicates a source bundle tuple.`);
        if (canonicalTuples.has(canonicalTuple)) problems.push(`${scenarioScope} duplicates a canonical bundle tuple.`);
        sourceTuples.add(sourceTuple);
        canonicalTuples.add(canonicalTuple);
        if (profile) {
          const implementation = `${sourceOwner ?? catalog.ownerPath}/🧬️schema/🧬️mutations/${canonical}/🧪️tests/${scenario.directoryName}`.normalize("NFC");
          const fixture = `${sourceOwner ?? catalog.ownerPath}/🧪️tests/🧫️fixtures/🧬️mutations/${canonical}/${scenario.directoryName}`.normalize("NFC");
          for (const destination of [implementation, fixture]) {
            const destinationKey = destination.replaceAll("\uFE0F", "").toLocaleLowerCase("und");
            if (destinationOwners.has(destinationKey)) problems.push(`${scenarioScope} collides at canonical pair root ${JSON.stringify(destination)}.`);
            destinationOwners.add(destinationKey);
          }
          const implementationReserve = taxonomy.semanticDescendantContracts[taxonomy.mutationCatalogProjection.implementationDescendantContractId]?.pathBudgetReserve.utf16Units ?? taxonomy.collisionPolicy.maxPathUtf16Units;
          const fixtureReserve = taxonomy.semanticDescendantContracts[taxonomy.mutationCatalogProjection.fixtureDescendantContractId]?.pathBudgetReserve.utf16Units ?? taxonomy.collisionPolicy.maxPathUtf16Units;
          if (!pathBudgetFitsWithReserve(implementation, implementationReserve, taxonomy.collisionPolicy) || !pathBudgetFitsWithReserve(fixture, fixtureReserve, taxonomy.collisionPolicy)) problems.push(`${scenarioScope} exceeds the path budget after a canonical pair descendant reserve.`);
        }
      }
    }
  }
  return problems;
}
