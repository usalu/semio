import { ifcRealPropertyUnits } from "./ifc-real-properties.ts";
import { equalIfcValue, equalIfcValueSteps, runIfcEditAsync, type IfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import type { IfcEditEvent, IfcEditHistory } from "../🧬️schema/🧬️mutations/🟦️.ts";
import type { IfcEntity, IfcSnapshot, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { captureIfcIoControlScope, ifcCheckpoint, type IfcIoControl } from "../🚪️io/control.ts";
import { IfcStepReader } from "../🚪️io/step-reader.ts";
import { prepareIfcStepSource } from "../🚪️io/step-source.ts";
import { ifcNumber, writeIfcStepValue } from "../🚪️io/step-values.ts";
import { writeIfc4x3OwnedEntityChunks } from "../🚪️io/step-writer.ts";

type SourceSlots = ReadonlyMap<bigint, ReadonlyMap<number, IfcValue>>;
type SourcePlan = {
    entities: SourceSlots;
    typedPropertySlots?: ReadonlyMap<bigint, ReadonlySet<number>>;
    typedPropertyBefore?: SourceSlots;
    reportedQuantities?: ReadonlyMap<bigint,"IFCQUANTITYLENGTH"|"IFCQUANTITYAREA"|"IFCQUANTITYVOLUME">;
    removed?: ReadonlySet<bigint>;
    addedIds?: ReadonlySet<bigint>;
    fileName?: readonly IfcValue[];
    fileNameFirst?: IfcValue;
};
const admittedSuffix = new WeakMap<SourcePlan, readonly IfcEntity[]>();
const unsetRetypes = new WeakMap<SourcePlan, Map<bigint, Set<number>>>();
type SourceScalarValidator = (ifcType: string, value: IfcValue, control: IfcIoControl) => Promise<boolean>;
type SourceEdit = { start: number; end: number; text: string | Blob };

async function sourceValueKind(value: IfcValue, control: IfcIoControl, allowLabel = false): Promise<"text" | "number" | "coordinates" | "references" | "placement-reference" | "typed-label" | "typed-boolean" | "typed-integer" | "typed-text" | "typed-logical" | "typed-real" | "typed-identifier" | "typed-count" | undefined> {
  if (allowLabel && value.kind === "typedValue" && value.value.items.length === 1) {
      const item = value.value.items[0];
      if (value.value.name === "IFCLABEL" && item?.kind === "string")
          return "typed-label";
      if (value.value.name === "IFCTEXT" && item?.kind === "string")
          return "typed-text";
      if (value.value.name === "IFCBOOLEAN" && item?.kind === "enum" && (item.value === "T" || item.value === "F"))
          return "typed-boolean";
      if (value.value.name === "IFCINTEGER" && item?.kind === "integer")
          return "typed-integer";
  }
  if (allowLabel && value.kind === 'typedValue' && value.value.items.length === 1) {
      const item = value.value.items[0], name = value.value.name;
      if (name === 'IFCLOGICAL' && item?.kind === 'enum' && ['T', 'F', 'U'].includes(item.value))
          return 'typed-logical';
      if (name === 'IFCIDENTIFIER' && item?.kind === 'string')
          return 'typed-identifier';
      if (name === "IFCCOUNTMEASURE" && (item?.kind === "real" || item?.kind === "integer")) return "typed-count";
      if (ifcRealPropertyUnits.has(name) && item?.kind === 'real')
          return 'typed-real';
  }
  if (value.kind === "string" || value.kind === "unset") return "text";
  if (value.kind === "integer" || value.kind === "real") return "number";
  if (value.kind === "reference") return "placement-reference";
  if (value.kind !== "aggregate" || !value.value.length) return;
  if (value.value.length === 3 && value.value.every(item => item.kind === "integer" || item.kind === "real")) return "coordinates";
  for (const [index, item] of value.value.entries()) {
    if (item.kind !== "reference") return;
    if (index && index % 1024 === 0) await ifcCheckpoint(control, "source-edit-references", index, value.value.length);
  }
  return "references";
}

async function sourceReplacement(value: IfcValue, control: IfcIoControl, references: boolean): Promise<string> {
  if (!references || value.kind !== "aggregate") return writeIfcStepValue(value);
  const items: string[] = [];
  for (const [index, item] of value.value.entries()) {
    if (index && index % 1024 === 0) await ifcCheckpoint(control, "source-edit-encode", index, value.value.length);
    items.push(writeIfcStepValue(item));
  }
  return "(" + items.join(",") + ")";
}

/** 🪶 Plan lexical replacements from the supported slots of the admitted applied history. */
async function planIfc4x3SourceInternal(diffs: readonly IfcDiff[], control: IfcIoControl = {}, allowTyped = false): Promise<SourcePlan | undefined> {
  const planned = new Map<bigint, Map<number, IfcValue>>();
  const removed = new Set<bigint>(), addedIds = new Set<bigint>();
  let fileName: readonly IfcValue[] | undefined;
  let scanned = 0;
  for (const diff of diffs) {
    if (++scanned % 1024 === 0) await ifcCheckpoint(control, "source-edit-plan", scanned, 0);
    if (diff.fileDescription || diff.fileSchema) return;
    for (const { id } of diff.entities?.removed ?? []) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "source-edit-plan", scanned, 0);
      if (addedIds.delete(id)) { planned.delete(id); continue; }
      if (removed.has(id)) return;
      removed.add(id);
      planned.delete(id);
    }
    for (const { entity } of diff.entities?.added ?? []) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "source-edit-plan", scanned, 0);
      if (removed.has(entity.id) || addedIds.has(entity.id) || planned.has(entity.id)) return;
      addedIds.add(entity.id);
    }
    if (diff.fileName) {
      if (diff.fileName[0]?.kind !== "string") return;
      fileName = diff.fileName;
    }
    for (const { id, diff: change } of diff.entities?.modified ?? []) {
      if (++scanned % 1024 === 0) await ifcCheckpoint(control, "source-edit-plan", scanned, 0);
      if (addedIds.has(id)) continue;
      if (removed.has(id) || change.name !== undefined || change.complex !== undefined || change.args?.added?.length || change.args?.removed?.length) return;
      let slots = planned.get(id);
      for (const { index, value } of change.args?.modified ?? []) {
        if (++scanned % 1024 === 0) await ifcCheckpoint(control, "source-edit-plan", scanned, 0);
        if (!await sourceValueKind(value, control, allowTyped)) return;
        if (!slots) { slots = new Map(); planned.set(id, slots); }
        slots.set(index, value);
      }
    }
  }
  control.signal?.throwIfAborted();
  const typedPropertySlots=new Map<bigint,ReadonlySet<number>>();
  if (allowTyped)
      for (const [id, slots] of planned) {
          const typed = new Set<number>();
          for (const [index, value] of slots)
              if (value.kind === 'typedValue')
                  typed.add(index);
          if (typed.size)
              typedPropertySlots.set(id, typed);
      }
  return { entities: planned, removed, addedIds, fileName, typedPropertySlots };
}
/** 🪶 Plan the existing untyped source lane. */
export async function planIfc4x3Source(diffs:readonly IfcDiff[],control:IfcIoControl={}):Promise<SourcePlan|undefined>{return planIfc4x3SourceInternal(diffs,control);}

function sectionStationMeasure(value:IfcValue):boolean {
  if(value.kind!=="typedValue"||value.value.name!=="IFCLENGTHMEASURE"||value.value.items.length!==1)return false;
  const item=value.value.items[0];
  if(item?.kind!=="real"&&item?.kind!=="integer")return false;
  const number=ifcNumber(item);
  return Number.isFinite(number)&&number>=0;
}

async function inspectArguments(reader: IfcStepReader, requested: ReadonlyMap<number, IfcValue>, output: SourceEdit[], labels?: ReadonlySet<number>, expected?: ReadonlyMap<number, IfcValue>, validateScalar?: SourceScalarValidator, retyped?: ReadonlySet<number>, captureEqual = false, sectionStation: "point"|"fixed"|undefined = undefined, quantityLength = false, placementSlots?:ReadonlyMap<number,boolean>): Promise<boolean> {
  await reader.take("(");
  let index = 0, matched = 0;
  if (!await reader.is(")")) {
    for (;;) {
      await reader.skip();
      const slot = index++, replacement = requested.get(slot);
      const start = replacement ? reader.origin() : 0;
      const before = await reader.value(0);
      if (replacement) {
        if(quantityLength&&(slot!==3||before.kind!=="real"||replacement.kind!=="real"))return false;
        const allowLabel=labels?.has(slot)??false,kind = await sourceValueKind(before, reader.control, allowLabel);
        const original=expected?.get(slot);
        const replacementKind = await sourceValueKind(replacement, reader.control, allowLabel);
        if (original) {
          if (!equalIfcValue(before, original)) return false;
          if (sectionStation&&(!sectionStationMeasure(before)||!sectionStationMeasure(replacement))) return false;
          if ((before.kind !== "unset" && before.kind !== "typedValue") ||
              (replacement.kind !== "unset" && replacement.kind !== "typedValue")) return false;
          if (before.kind === "typedValue" && replacement.kind === "typedValue" &&
              before.value.name !== replacement.value.name && !retyped?.has(slot)) return false;
          for (const value of [before, replacement]) {
            if (value.kind === "unset") continue;
            if (value.kind !== "typedValue" || value.value.items.length !== 1 ||
                (!sectionStation&&!await sourceValueKind(value, reader.control, true)) || !validateScalar ||
                !await validateScalar(value.value.name, value.value.items[0]!, reader.control)) return false;
          }
        } else if(replacementKind==="placement-reference"){
          const optional=placementSlots?.get(slot);
          if(optional===undefined||before.kind!=="reference"&&!(optional&&before.kind==="unset"))return false;
        } else if (!kind || kind !== replacementKind) return false;
        matched++;
        const same = kind === "references"
          ? await runIfcEditAsync(equalIfcValueSteps(before, replacement), { signal: reader.control.signal, yieldEvery: 256 })
          : equalIfcValue(before, replacement);
        if (!same || captureEqual) {
          output.push({ start, end: reader.source.offset(reader.at - 1) + 1,
            text: await sourceReplacement(replacement, reader.control, kind === "references") });
        }
      }
      if (await reader.is(")")) break;
      await reader.take(",");
    }
  }
  await reader.take(")");
  await reader.take(";");
  return matched === requested.size && (!quantityLength || index===4) && (!expected || index === (sectionStation==="point"?5:sectionStation==="fixed"?6:4));
}

async function inspectFileName(reader: IfcStepReader, requested: readonly IfcValue[], output: SourceEdit[], control: IfcIoControl): Promise<boolean> {
  await reader.take("(");
  for (const [index, replacement] of requested.entries()) {
    if (index > 0) await reader.take(",");
    await reader.skip();
    const start = reader.origin();
    const before = await reader.value(0);
    if (await runIfcEditAsync(equalIfcValueSteps(before, replacement), { signal: control.signal, yieldEvery: 256 })) continue;
    if (index !== 0 || before.kind !== "string" || replacement.kind !== "string") return false;
    output.push({ start, end: reader.source.offset(reader.at - 1) + 1, text: writeIfcStepValue(replacement) });
  }
  await reader.take(")");
  await reader.take(";");
  return true;
}

async function inspectFileNameFirst(reader: IfcStepReader, replacement: IfcValue, output: SourceEdit[]): Promise<boolean> {
  await reader.take("(");
  await reader.skip();
  const start = reader.origin(), before = await reader.value(0);
  if (before.kind !== "string" || replacement.kind !== "string") return false;
  if (!equalIfcValue(before, replacement)) output.push({ start, end: reader.source.offset(reader.at - 1) + 1, text: writeIfcStepValue(replacement) });
  await reader.skipStatementTail("source-edit-scan");
  return true;
}

/** ✍️ Locate changed slots in a retained, previously admitted IFC4.3 source. */
export async function inspectIfc4x3Source(text: string, requested: SourcePlan, original: IfcIoControl = {}, validateScalar?: SourceScalarValidator, captureEqual = false): Promise<SourceEdit[] | undefined> {
  const scope = captureIfcIoControlScope(original);
  const control = scope.control;
  return scope.run(async () => {
    control.signal?.throwIfAborted();
    const changes = requested.entities.size + (requested.removed?.size ?? 0), addedIds = new Set<bigint>();
    let copied = 0;
    for (const id of requested.addedIds ?? []) {
      if (++copied % 1024 === 0) await ifcCheckpoint(control, "source-append-identities", copied, 0);
      addedIds.add(id);
    }
    const added = admittedSuffix.get(requested);
    if ((added?.length ?? 0) !== addedIds.size) return;
    const seenAdded = new Set<bigint>(), placementTargets=new Map<bigint,string>();
    for (const [index, entity] of (added ?? []).entries()) {
      if (index % 1024 === 0) await ifcCheckpoint(control, "source-append-identities", index, addedIds.size);
      if (!addedIds.has(entity.id) || seenAdded.has(entity.id) || requested.removed?.has(entity.id) || requested.entities.has(entity.id)) return;
      seenAdded.add(entity.id);
      if(entity.name==="IFCCARTESIANPOINT"||entity.name==="IFCAXIS2PLACEMENT3D"||entity.name==="IFCDIRECTION")placementTargets.set(entity.id,entity.name);
    }
    if (!changes && !addedIds.size && !requested.fileName && !requested.fileNameFirst) return [];
    if (requested.fileName && requested.fileNameFirst) return;
    const reader = new IfcStepReader(await prepareIfcStepSource(text, control), control);
    const output: SourceEdit[] = [];
    await reader.take("ISO-10303-21");
    await reader.take(";");
    await reader.take("HEADER");
    await reader.take(";");
    for (const key of ["FILE_DESCRIPTION", "FILE_NAME", "FILE_SCHEMA"]) {
      if (await reader.word() !== key) return;
      if (key === "FILE_NAME" && requested.fileName) {
        if (!await inspectFileName(reader, requested.fileName, output, control)) return;
      } else if (key === "FILE_NAME" && requested.fileNameFirst) {
        if (!await inspectFileNameFirst(reader, requested.fileNameFirst, output)) return;
      } else await reader.skipStatementTail("source-edit-scan");
    }
    await reader.take("ENDSEC");
    await reader.take(";");
    await reader.take("DATA");
    await reader.take(";");
    if (!changes && !addedIds.size) return output;
    let scanned = 0, found = 0;
    while (!await reader.is("ENDSEC")) {
      if (++scanned % reader.batch === 0) await ifcCheckpoint(control, "source-edit-slots", reader.origin(), text.length);
      const start = reader.origin(), id = await reader.id();
      if (addedIds.has(id)) return;
      await reader.take("=");
      const slots = requested.entities.get(id);
      if (requested.removed?.has(id)) {
        if (slots) return;
        await reader.skipStatementTail("source-edit-scan");
        output.push({ start, end: reader.source.offset(reader.at - 1) + 1, text: "" });
      } else {
        if (!slots) { await reader.skipStatementTail("source-edit-scan"); continue; }
        if (await reader.is("(")) return;
        const name=await reader.word(),expected=requested.typedPropertyBefore?.get(id),quantityName=requested.reportedQuantities?.get(id),quantityLength=quantityName!==undefined;
        if(quantityLength&&(name!==quantityName||slots.size!==1||!slots.has(3)))return;
        const sectionStation=expected?.has(0)===true&&name==="IFCPOINTBYDISTANCEEXPRESSION"?"point":name==="IFCFIXEDREFERENCESWEPTAREASOLID"&&expected&&[...expected.keys()].every(index=>index===3||index===4)?"fixed":undefined;
        if(expected&&(!sectionStation&&(expected.size!==1||name!=="IFCPROPERTYSINGLEVALUE"||!expected.has(2))||sectionStation==="point"&&expected.size!==1||sectionStation==="fixed"&&(expected.size!==slots.size||[...slots.keys()].some(index=>!expected.has(index)))))return;
        const placementSlots=new Map<number,boolean>();
        if(placementTargets.size)for(const [slot,value] of slots){
          if(value.kind!=="reference")continue;
          const target=placementTargets.get(value.value);
          if(name==="IFCLOCALPLACEMENT"&&slot===1&&target==="IFCAXIS2PLACEMENT3D")placementSlots.set(slot,false);
          if(name==="IFCAXIS2PLACEMENT3D"&&slot===0&&target==="IFCCARTESIANPOINT")placementSlots.set(slot,false);
          if(name==="IFCAXIS2PLACEMENT3D"&&(slot===1||slot===2)&&target==="IFCDIRECTION")placementSlots.set(slot,true);
        }
        if (!await inspectArguments(reader, slots, output, requested.typedPropertySlots?.get(id), expected, validateScalar, unsetRetypes.get(requested)?.get(id), captureEqual, sectionStation, quantityLength, placementSlots)) return;
      }
      if (++found === changes && !addedIds.size) {
        await ifcCheckpoint(control, "source-edit-slots", reader.origin(), text.length);
        return output;
      }
    }
    if (found !== changes) return;
    if (addedIds.size) {
      const at = reader.origin(), lastLine = text.lastIndexOf("\n", at - 1);
      const newline = lastLine > 0 && text[lastLine - 1] === "\r" ? "\r\n" : "\n";
      let previous = at - 1, whitespace = 0;
      while (previous >= 0 && (text[previous] === " " || text[previous] === "\t")) {
        previous--;
        if (++whitespace % 4096 === 0) await ifcCheckpoint(control, "source-append-trivia", whitespace, 0);
      }
      const atLineStart = previous < 0 || text[previous] === "\n" || text[previous] === "\r";
      const chunks: BlobPart[] = atLineStart ? [] : [newline];
      for await (const chunk of writeIfc4x3OwnedEntityChunks(added!, newline, control)) chunks.push(chunk);
      output.push({ start: at, end: at, text: new Blob(chunks) });
    }
    return output;
  });
}

export type IfcCandidateSource = {event:IfcEditEvent;snapshot:IfcSnapshot};

/** 📜 Derives exact source spans for the committed or prepared edit revision. */
export async function planIfc4x3SourceHistory(history: IfcEditHistory, control: IfcIoControl, pending?:IfcCandidateSource): Promise<SourcePlan | undefined> {
  const revision = history.revision;
  if(pending&&pending.event.revision!==revision+1)return;
  const events = await history.readEvents({ signal: control.signal, onProgress: control.progress, yieldEvery: 256 });
  if (history.revision !== revision) return;
  if(pending)events.push(pending.event);
  const active: typeof events[number][] = [];
  for (const [index, event] of events.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "source-edit-history", index, events.length);
    if (event.kind === "undo") active.pop();
    else active.push(event);
  }
  const diffs: IfcDiff[] = [];
  for (const [index, event] of active.entries()) {
      if (index % 1024 === 0)
          await ifcCheckpoint(control, 'source-property-history', index, active.length);
      diffs.push(event.diff);
  }
  const plan = await planIfc4x3SourceInternal(diffs, control, true);
  if (!plan || history.revision !== revision) return;
  const typedSlots = new Map(plan.typedPropertySlots);
  let discovery = 0;
  const unsetSeen = new Map<bigint, Set<number>>();
  for (const event of active) {
    for (const change of [...event.diff.entities?.modified ?? [], ...event.inverse.entities?.modified ?? []]) {
      for (const entry of change.diff.args?.modified ?? []) {
        if (++discovery % 1024 === 0) await ifcCheckpoint(control, "source-property-unset", discovery, 0);
        const final = plan.entities.get(change.id)?.get(entry.index);
        if (final?.kind === "typedValue" && entry.value.kind === "unset" && event.diff.entities?.modified?.some(item => item === change)) {
          const slots = unsetSeen.get(change.id) ?? new Set<number>();
          slots.add(entry.index);
          unsetSeen.set(change.id, slots);
        }
        if (final?.kind !== "unset" || entry.value.kind !== "typedValue") continue;
        const slots = new Set(typedSlots.get(change.id) ?? []);
        slots.add(entry.index);
        typedSlots.set(change.id, slots);
      }
    }
  }
  plan.typedPropertySlots = typedSlots;
  unsetRetypes.set(plan, unsetSeen);
  if (plan.typedPropertySlots?.size) {
    const before = new Map<bigint, Map<number, IfcValue>>();
    for (const [id,slots] of plan.typedPropertySlots) {
      if(slots.size===1&&slots.has(2))continue;
      const valid=slots.size===1&&slots.has(0)||slots.size>=1&&slots.size<=2&&[...slots].every(index=>index===3||index===4);
      if(!valid||[...slots].some(index=>{const value=plan.entities.get(id)?.get(index);return !value||!sectionStationMeasure(value);}))return;
    }
    let visited = 0;
    for (const event of active) {
        const inverses = new Map<bigint, Map<number, IfcValue>>();
        for (const change of event.inverse.entities?.modified ?? []) {
            if (++visited % 1024 === 0)
                await ifcCheckpoint(control, 'source-property-before', visited, 0);
            if (!plan.typedPropertySlots.has(change.id))
                continue;
            const values = new Map<number, IfcValue>();
            for (const entry of change.diff.args?.modified ?? []) {
                if (++visited % 1024 === 0)
                    await ifcCheckpoint(control, 'source-property-before', visited, 0);
                values.set(entry.index, entry.value);
            }
            inverses.set(change.id, values);
        }
        for (const change of event.diff.entities?.modified ?? []) {
            if (++visited % 1024 === 0)
                await ifcCheckpoint(control, 'source-property-before', visited, 0);
            const slots = plan.typedPropertySlots.get(change.id);
            if (!slots)
                continue;
            for (const entry of change.diff.args?.modified ?? []) {
                if (++visited % 1024 === 0)
                    await ifcCheckpoint(control, 'source-property-before', visited, 0);
                if (!slots.has(entry.index) || before.get(change.id)?.has(entry.index))
                    continue;
                const inverse = inverses.get(change.id)?.get(entry.index);
                if (!inverse||entry.index!==2&&!sectionStationMeasure(inverse))
                    return;
                let values = before.get(change.id);
                if (!values) {
                    values = new Map();
                    before.set(change.id, values);
                }
                values.set(entry.index, inverse);
            }
        }
    }
    if(before.size!==plan.typedPropertySlots.size)return;
    plan.typedPropertyBefore=before;
  }
  if (history.revision !== revision) return;
  if (!plan.addedIds?.size) return plan;
  const snapshot = pending?.snapshot ?? await history.readSnapshot({ signal: control.signal, onProgress: control.progress, yieldEvery: 256 });
  if (history.revision !== revision || plan.addedIds.size > snapshot.entities.length) return;
  const start = snapshot.entities.length - plan.addedIds.size;
  for (let index = start; index < snapshot.entities.length; index++) {
    if ((index - start) % 1024 === 0) await ifcCheckpoint(control, "source-append-suffix", index - start, plan.addedIds.size);
    if (!plan.addedIds.has(snapshot.entities[index]!.id)) return;
  }
  if (history.revision !== revision) return;
  const result = { ...plan };
  const retypes = unsetRetypes.get(plan);
  if (retypes) unsetRetypes.set(result, retypes);
  admittedSuffix.set(result, snapshot.entities.slice(start));
  return result;
}

/** 🔐 Verify the entire original byte stream before trusting decoded UTF-8 offsets. */
export async function certifyIfcSourceUtf8(original: Blob, decoded: string, control: IfcIoControl): Promise<boolean> {
  const reader = original.stream().getReader(), decoder = new TextDecoder("utf-8", { fatal: true });
  let units = 0, bytes = 0, finished = false;
  const compare = (text: string): boolean => {
    if (decoded.slice(units, units + text.length) !== text) return false;
    units += text.length;
    return true;
  };
  try {
    for (;;) {
      control.signal?.throwIfAborted();
      const part = await reader.read();
      if (part.done) { finished = true; break; }
      bytes += part.value.byteLength;
      let text: string;
      try { text = decoder.decode(part.value, { stream: true }); } catch { return false; }
      if (!compare(text)) return false;
      await ifcCheckpoint(control, "source-edit-utf8", bytes, original.size);
    }
    let tail: string;
    try { tail = decoder.decode(); } catch { return false; }
    return compare(tail) && units === decoded.length && bytes === original.size;
  } finally {
    if (!finished) try { await reader.cancel(); } catch {}
    reader.releaseLock();
  }
}

/** 📤 Copy original byte ranges and encode only the admitted replacement tokens. */
export async function spliceIfc4x3SourceBlob(original: Blob, decoded: string, edits: readonly SourceEdit[], control: IfcIoControl): Promise<Blob | undefined> {
  if (!edits.length) {
    await ifcCheckpoint(control, "source-edit-output", original.size, original.size);
    return original;
  }
  if (!await certifyIfcSourceUtf8(original, decoded, control)) return;
  const header = new Uint8Array(await original.slice(0, 3).arrayBuffer());
  let byte = header.length === 3 && header[0] === 239 && header[1] === 187 && header[2] === 191 ? 3 : 0;
  let unit = 0, priorByte = 0;
  const encoder = new TextEncoder();
  const parts: BlobPart[] = [];
  const advance = async (target: number) => {
    while (unit < target) {
      let end = Math.min(target, unit + 8192);
      const last = decoded.charCodeAt(end - 1);
      if (end < target && last >= 0xd800 && last <= 0xdbff) end--;
      byte += encoder.encode(decoded.slice(unit, end)).length;
      unit = end;
      if (unit < target) await ifcCheckpoint(control, "source-edit-offsets", byte, original.size);
    }
    return byte;
  };
  for (const [index, edit] of edits.entries()) {
    if (index % 256 === 0) await ifcCheckpoint(control, "source-edit-output", byte, original.size);
    if (!Number.isSafeInteger(edit.start) || !Number.isSafeInteger(edit.end) || edit.start < unit || edit.end < edit.start || edit.end > decoded.length ||
        (edit.end === edit.start && (typeof edit.text === "string" ? !edit.text.length : !edit.text.size))) return;
    const start = await advance(edit.start);
    const end = await advance(edit.end);
    if (end > original.size || await original.slice(start, end).text() !== decoded.slice(edit.start, edit.end)) return;
    parts.push(original.slice(priorByte, start), edit.text);
    priorByte = end;
  }
  parts.push(original.slice(priorByte));
  await ifcCheckpoint(control, "source-edit-output", original.size, original.size);
  return new Blob(parts, { type: "application/x-ifc" });
}
