/** 🪶 Admits a retained typed distance only for its native station slot. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
export const sourceEdits=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/source-edits.ts");
const once=(source:string,old:string,result:string)=>{
  assert.equal(source.split(old).length,2,old);
  return source.replace(old,()=>result);
};

export function stationSourceEdits(source=readFileSync(sourceEdits,"utf8")):string {
  const values='import { writeIfcStepValue } from "../🚪️io/step-values.ts";';
  source=once(source,values,'import { ifcNumber, writeIfcStepValue } from "../🚪️io/step-values.ts";');
  const marker='async function inspectArguments(';
  source=once(source,marker,`function sectionStationMeasure(value:IfcValue):boolean {
  if(value.kind!=="typedValue"||value.value.name!=="IFCLENGTHMEASURE"||value.value.items.length!==1)return false;
  const item=value.value.items[0];
  if(item?.kind!=="real"&&item?.kind!=="integer")return false;
  const number=ifcNumber(item);
  return Number.isFinite(number)&&number>=0;
}

`+marker);
  source=once(source,'retyped?: ReadonlySet<number>, captureEqual = false): Promise<boolean>',
    'retyped?: ReadonlySet<number>, captureEqual = false, sectionStation = false): Promise<boolean>');
  source=once(source,'          if (!equalIfcValue(before, original)) return false;',
    '          if (!equalIfcValue(before, original)) return false;\n          if (sectionStation&&(!sectionStationMeasure(before)||!sectionStationMeasure(replacement))) return false;');
  source=once(source,'!await sourceValueKind(value, reader.control, true) || !validateScalar ||',
    '(!sectionStation&&!await sourceValueKind(value, reader.control, true)) || !validateScalar ||');
  source=once(source,'  return matched === requested.size && (!expected || index === 4);',
    '  return matched === requested.size && (!expected || index === (sectionStation?5:4));');
  source=once(source,`        if(expected&&(name!=='IFCPROPERTYSINGLEVALUE'||expected.size!==1||!expected.has(2)))return;
        if (!await inspectArguments(reader, slots, output, requested.typedPropertySlots?.get(id), expected, validateScalar, unsetRetypes.get(requested)?.get(id), captureEqual)) return;`,
    `        const sectionStation=expected?.has(0)===true&&name==="IFCPOINTBYDISTANCEEXPRESSION";
        if(expected&&(expected.size!==1||!sectionStation&&(name!=="IFCPROPERTYSINGLEVALUE"||!expected.has(2))))return;
        if (!await inspectArguments(reader, slots, output, requested.typedPropertySlots?.get(id), expected, validateScalar, unsetRetypes.get(requested)?.get(id), captureEqual, sectionStation)) return;`);
  source=once(source,`    for (const slots of plan.typedPropertySlots.values()) {
      if (slots.size !== 1 || !slots.has(2)) return;
    }`,
    `    for (const [id,slots] of plan.typedPropertySlots) {
      if(slots.size!==1)return;
      if(slots.has(2))continue;
      const station=plan.entities.get(id)?.get(0);
      if(!slots.has(0)||!station||!sectionStationMeasure(station))return;
    }`);
  return once(source,'                if (!inverse)\n                    return;',
    '                if (!inverse||entry.index===0&&!sectionStationMeasure(inverse))\n                    return;');
}
