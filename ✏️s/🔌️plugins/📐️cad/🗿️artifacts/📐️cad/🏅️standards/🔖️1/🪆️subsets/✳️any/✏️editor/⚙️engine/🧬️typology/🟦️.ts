// #region 🧲️Header
/** 🧭️ `@semio-tech/cad-js` — CAD domain module facet. See `cad/AGENTS.md`. */
import { ephemeralMap, ephemeralWeakMap } from "@semio-tech/framework";
import type { ArcPlaneFrame, EdgeCurve, EdgeGroup, EdgeInfo, FaceGroup, FaceInfo, MeshTransfer, Vec3 } from "@semio-tech/framework/3d";
import { emptyMeshTransfer, kernelGeometry, solidRef } from "@semio-tech/framework/3d";
// #endregion 🧲️Header


import { ObjectRef, TypologyPrimitiveKind, TypologyRef } from "@semio-tech/s-spatial-kernel-ts/geometry";
import { type LocalizedLabel, dataLabel, localizedLabelAssetName } from "@semio-tech/s-spatial-kernel-ts/geometry/localized-label";
import { TypologySpec, loadTypology, typologyForInteraction } from "@semio-tech/s-spatial-kernel-ts/geometry/typology";
import { Model } from "@semio-tech/s-spatial-kernel-ts/geometry/model";
import { listTypologiesForModelDefinition } from "@semio-tech/s-spatial-kernel-ts/geometry/definition-ownership";
import type { ModelDiff } from "@semio-tech/s-spatial-kernel-ts/spatial";
import type { ActionSpec } from "../🎬️actions/🧬️action-contract/🟦️.ts";
import { loadSpatialInteraction } from "../🗿️artifact/📚️interaction-catalog/🟦️.ts";



// #region 📦️🧬️typology
// #region 🏗️TypologyConstruct
/** 🏷️ PascalCase object name from a typology label (`External Wall` → `ExternalWall`). */
export function typologyObjectPascalFromLabel(label: string): string {
  return label
    .replace(/[^a-zA-Z0-9]+/g, " ")
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .map((word) => word.charAt(0).toUpperCase() + word.slice(1))
    .join("");
}

/** 🧭️ The `construct*` interaction id a typology's construct kit ships under. */
export function typologyConstructInteractionId(typology: string, label: LocalizedLabel): string {
  const parts = typology.split(".");
  const prefix = parts.length > 1 ? `${parts.slice(0, -1).join(".")}.` : "";
  return `${prefix}construct${typologyObjectPascalFromLabel(localizedLabelAssetName(label))}`;
}

/** 📄️ Declarative capability action JSON for typology construction steps. */
export function capabilityActionSpecJson(id: string, label: LocalizedLabel): ActionSpec {
  return {
    schema: "spatial.action",
    id,
    version: "1.0.0",
    label,
    steps: [
      { operation: "kernel.call", function: "spatial.action.capability", assignTo: "result" },
      { operation: "return", result: { kind: "var", name: "result" } },
    ],
  } as ActionSpec;
}

/** 🏗️ True when a typology ships exactly its construct interaction, whose commit builds the parts itself. */
export function typologyHasNativeConstructKit(typology: TypologySpec): boolean {
  return typology.interactions.length === 1 && typology.interactions[0] === typologyConstructInteractionId(typology.id, typology.label) && typology.actions.length === 0;
}

/** 🏗️ Typologies in a model definition that expose the native construct interaction. */
export function listConstructableTypologiesForModelDefinition(modelDefinitionId: string): readonly TypologySpec[] {
  return listTypologiesForModelDefinition(modelDefinitionId).filter(typologyHasNativeConstructKit);
}

/** 🧭️ Typology id for an interaction commit (`construct` kit or typology `interactions` list). */
export function typologyIdForInteractionCommit(interactionId: string): string | null {
  const fromTypology = typologyForInteraction(interactionId)?.id;
  if (fromTypology) return fromTypology;
  const produces = loadSpatialInteraction(interactionId)?.produces?.typology;
  return typeof produces === "string" && produces.length > 0 ? produces : null;
}

/** 📦️ Binds a typology object row to the primary primitive added by a create/construct diff. */
export function ensureTypologyObjectFromCreateDiff(model: Model, typology: string, diff: ModelDiff): ObjectRef | null {
  const typologySpec = loadTypology(typology);
  if (!typologySpec || typologySpec.primitiveKinds.length === 0) return null;
  const candidates: { readonly kind: TypologyPrimitiveKind; readonly id: string }[] = [];
  const solidId = diff.solids?.added?.[0]?.id;
  const faceId = diff.faces?.added?.[0]?.id;
  const wireId = diff.wires?.added?.[0]?.id;
  const edgeId = diff.edges?.added?.[0]?.id;
  if (solidId && typologySpec.primitiveKinds.includes("solid")) candidates.push({ kind: "solid", id: solidId });
  if (faceId && typologySpec.primitiveKinds.includes("surface")) candidates.push({ kind: "surface", id: faceId });
  if (wireId && typologySpec.primitiveKinds.includes("curve")) candidates.push({ kind: "curve", id: wireId });
  if (edgeId && typologySpec.primitiveKinds.includes("curve")) candidates.push({ kind: "curve", id: edgeId });
  const picked = candidates[0];
  if (!picked) return null;
  const typologyObjectId = typology as ObjectRef;
  const objectId = model.objects[typologyObjectId] ? (String(picked.id) as ObjectRef) : typologyObjectId;
  model.objects[objectId] = {
    id: objectId,
    typology: typology as TypologyRef,
    primitives: { [picked.kind]: String(picked.id) },
  };
  model.bump();
  return objectId;
}

// #endregion 🏗️TypologyConstruct

// #endregion 📦️🧬️typology
