/** 🧪️ The one entry point of the retained schema checks that export no test of their own; every oracle here is independent of the code it judges. */
import { test } from "bun:test";
import { isDeepStrictEqual } from "node:util";
import jsonPatch from "fast-json-patch";
import type { Operation } from "fast-json-patch";
import { Vector2 } from "three";
import { graphValid } from "../../🧬️mutations/🧪️tests/✅️validation/oracle.mjs";
import { checkFinalGraphBindings } from "../../✅️validation/👁️graph/🔗️bindings/🧪️tests.ts";
import { checkVirtualFinalGraph } from "../../✅️validation/👁️graph/🧪️tests.ts";
import { checkRetainedGraphValidation } from "../../✅️validation/🧳️retained/🧪️tests.ts";
import { checkDrawingReferences } from "../../✅️validation/🧳️retained/🪆️references/🧪️tests/🟦️.ts";
import { checkCentralFinalGraph } from "../../🔺️diff/🧳️retained/🪡️apply/👁️final-graph/🧪️tests.ts";
import { checkDocumentEquality } from "../../🧬️mutations/🧳️retained/📄️document/⚖️equality/🧪️tests/🟦️.ts";
import { checkDocumentDecision } from "../../🧬️mutations/🧳️retained/📄️document/🧪️tests/🎚️decision.ts";
import { checkDocumentPublication } from "../../🧬️mutations/🧳️retained/📄️document/🧪️tests/🔺️output.ts";
import { checkDocumentField } from "../../🧬️mutations/🧳️retained/📄️document/🪡️field/🧪️tests/🟦️.ts";
import { checkOverridePublication } from "../../🧬️mutations/🧳️retained/📎️overrides/🧪️tests/🔺️output.ts";
import { checkOverridePlan } from "../../🧬️mutations/🧳️retained/📎️overrides/🧪️tests/🗺️plan.ts";
import { checkOverrideDecision } from "../../🧬️mutations/🧳️retained/📎️overrides/🧪️tests/🟦️.ts";
import { checkStorySplicePlan } from "../../🧬️mutations/🧳️retained/📖️story/🧪️tests/🗺️plan.ts";
import { checkDebugScalars } from "../../🧬️mutations/🧳️retained/🖼️frame/👥️batch/⚠️message/🔣debug/🧪️tests/🟦️.ts";
import { checkDynamicMessages } from "../../🧬️mutations/🧳️retained/🖼️frame/👥️batch/⚠️message/🧪️tests/🟦️.ts";
import { checkFrameSelectionPlan } from "../../🧬️mutations/🧳️retained/🖼️frame/👥️batch/🗺️plan/🧪️tests/🟦️.ts";
import { checkBatchIssuance } from "../../🧬️mutations/🧳️retained/🖼️frame/👥️batch/🧪️tests/🟦️.ts";
import { checkLayoutDrawingSource } from "../../🪆️drawing/📖️source/🧪️tests.ts";

const patched = <T>(before: T, operations: readonly unknown[]): T => jsonPatch.applyPatch(structuredClone(before), structuredClone(operations) as Operation[], true, false).newDocument as T;

/** 👁️ Lends typed descendants of a frozen original by ordinal, with key orders captured before any check runs. */
function originalSource(original: unknown): any {
  const keys = new Map<unknown, string[]>();
  const scan = (value: unknown): void => {
    if (value === null || typeof value !== "object" || keys.has(value)) return;
    if (ArrayBuffer.isView(value)) { keys.set(value, []); return; }
    const names = Array.isArray(value) ? [] : Object.keys(value).filter((key) => (value as any)[key] !== undefined);
    keys.set(value, names);
    if (Array.isArray(value)) value.forEach(scan); else names.forEach((key) => scan((value as any)[key]));
    Object.freeze(value);
  };
  scan(original);
  const indexed = (value: unknown): value is ArrayLike<unknown> => Array.isArray(value) || ArrayBuffer.isView(value);
  const view = (value: any): any => ({
    original,
    node() {
      if (typeof value === "string") return { kind: "text", value };
      if (indexed(value)) return { kind: "array", count: value.length, ...(ArrayBuffer.isView(value) ? { storage: "bytes" } : {}) };
      return value !== null && typeof value === "object" ? { kind: "object", count: keys.get(value)!.length } : { kind: "scalar", value };
    },
    child: (index: number) => view(indexed(value) ? value[index] : value[keys.get(value)![index]!]),
    key: (index: number) => keys.get(value)![index],
  });
  return view(original);
}

const escapes = new Map([[34, '\\"'], [92, "\\\\"], [10, "\\n"], [13, "\\r"], [9, "\\t"], [0, "\\0"]]);
/** 🔤️ One scalar as the platform's Unicode tables say a debug literal writes it. */
function debugScalar(scalar: string): string {
  const point = scalar.codePointAt(0)!;
  if (escapes.has(point)) return escapes.get(point)!;
  if (point >= 32 && point <= 126) return scalar;
  return /[\p{Cc}\p{Co}\p{Cf}\p{White_Space}\p{Grapheme_Extend}\p{Default_Ignorable_Code_Point}]|\P{Assigned}/u.test(scalar) ? "\\u{" + point.toString(16) + "}" : scalar;
}

/** 📐️ The frame transforms computed with three.js vectors. */
function transformed(kind: string, payload: any, box: any) {
  const center = new Vector2(box.x + box.w / 2, box.y + box.h / 2), pivot = new Vector2(payload.pivotX ?? 0, payload.pivotY ?? 0);
  let width = box.w, height = box.h, rotation = box.rotation;
  if (kind === "DragFrames") center.add(new Vector2(payload.dx, payload.dy));
  else if (kind === "RotateFrames") { center.rotateAround(pivot, payload.angle); rotation += payload.angle; }
  else { center.sub(pivot).multiply(new Vector2(payload.sx, payload.sy)).add(pivot); width *= payload.sx; height *= payload.sy; }
  center.sub(new Vector2(width / 2, height / 2));
  return { x: center.x, y: center.y, w: width, h: height, rotation };
}

/** 🎚️ Page override admission restated over plain records. */
function admitsOverrides(before: any, event: any) {
  const proposal = event.SetPageOverrides, page = before.pages.find((row: any) => row.id === proposal.id);
  if (!page) return { admitted: false, unchanged: false, error: "mutation.target-missing" };
  const parent = before.parentPages.find((row: any) => row.id === page.parentPageId), rows = proposal.overrides;
  const admitted = Boolean(rows.length <= 64 && (page.parentPageId === null ? rows.length === 0 : parent && new Set(rows.map((row: any) => row.objectId)).size === rows.length && rows.every((row: any) => parent.frames.some((frame: any) => frame.id === row.objectId) && (row.bounds === null || (Object.values(row.bounds).every(Number.isFinite) && row.bounds.w >= 0 && row.bounds.h >= 0)))));
  return { admitted, unchanged: admitted && isDeepStrictEqual(page.overrides, rows), ...(admitted ? {} : { error: "mutation.invariant" }) };
}

const literal = (piece: any, original: readonly string[]): string => "literal" in piece ? piece.literal : "number" in piece ? String(piece.number) : "escapedOriginal" in piece ? Array.from(original[piece.escapedOriginal]!, debugScalar).join("") : original[piece.original]!;

const checks: Record<string, () => unknown> = {
  "final graph bindings": () => checkFinalGraphBindings(),
  "virtual final graph": () => checkVirtualFinalGraph(graphValid),
  "retained graph validation": () => checkRetainedGraphValidation(graphValid),
  "drawing references": () => checkDrawingReferences({ valid: graphValid }),
  "central final graph": () => checkCentralFinalGraph({ apply: patched, valid: graphValid }),
  "document equality": () => checkDocumentEquality({ equal: isDeepStrictEqual, source: originalSource }),
  "document decision": () => checkDocumentDecision({ valid: graphValid, equal: isDeepStrictEqual, source: originalSource }),
  "document publication": () => checkDocumentPublication({ equal: isDeepStrictEqual, source: originalSource, apply: patched }),
  "document field": () => checkDocumentField({ copy: structuredClone, equal: isDeepStrictEqual, source: originalSource }),
  "override publication": () => checkOverridePublication({ apply: patched }),
  "override plan": () => checkOverridePlan({ unchanged: (before, next) => before.flatMap((row, index) => next.some((candidate) => isDeepStrictEqual(row, candidate)) ? [index] : []) }),
  "override decision": () => checkOverrideDecision({ admit: admitsOverrides }),
  "story splice plan": () => checkStorySplicePlan({ equal: isDeepStrictEqual }),
  "debug scalars": () => checkDebugScalars({ body: debugScalar }),
  "dynamic messages": () => checkDynamicMessages({ render: (pieces, original) => pieces.map((piece) => literal(piece, original)).join(""), targets: (indexes, original) => indexes.map((index) => original[index]!) }),
  "frame selection plan": () => checkFrameSelectionPlan({ transform: transformed }),
  "batch issuance": () => checkBatchIssuance({ apply: patched }),
  "layout drawing source": () => checkLayoutDrawingSource(),
};

for (const [name, check] of Object.entries(checks)) test(name, () => { check(); }, 600000);
