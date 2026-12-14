import { isAbsolute, resolve } from "node:path";

/** 🧭️ A read-only decision over independently observed dependency image and volume custody. */
export type RepositoryDependencyPlacementFactsV1 = Readonly<{ alternate: string | null; defaultBorn: boolean; activeOwners: number; alternateProvisioned: boolean; sameVolume: boolean }>;
export type RepositoryDependencyPlacementDecisionV1 = "default" | "alternate" | "refuse";

/** 🛂️ Plans from detached facts only; backend custody and per-volume admission must be verified before use. */
export function repositoryDependencyPlacementDecisionV1(facts: RepositoryDependencyPlacementFactsV1): RepositoryDependencyPlacementDecisionV1 {
 if (!facts || typeof facts !== "object" || !Number.isSafeInteger(facts.activeOwners) || facts.activeOwners < 0 || typeof facts.defaultBorn !== "boolean" || typeof facts.alternateProvisioned !== "boolean" || typeof facts.sameVolume !== "boolean") return "refuse";
 if (facts.alternate === null) return "default";
 if (typeof facts.alternate !== "string" || !isAbsolute(facts.alternate) || resolve(facts.alternate) !== facts.alternate || facts.alternate.length > 256 || /[\u0000-\u001f\u007f]/u.test(facts.alternate)) return "refuse";
 return !facts.defaultBorn && facts.activeOwners === 0 && facts.alternateProvisioned && !facts.sameVolume ? "alternate" : "refuse";
}
