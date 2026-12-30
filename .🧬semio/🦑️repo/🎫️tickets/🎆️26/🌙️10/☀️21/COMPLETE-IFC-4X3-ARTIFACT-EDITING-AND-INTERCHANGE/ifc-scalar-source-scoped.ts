import { readableScalarSource } from "./ifc-scalar-source-readable.ts";

function replace(source: string, anchor: string | RegExp, value: string): string {
  const match=typeof anchor==="string"?source.includes(anchor):anchor.test(source);
  if (!match) throw Error("Scalar source validation anchor changed: " + anchor);
  return source.replace(anchor,value);
}

export function scopedScalarSource(input: string): string {
  let source = readableScalarSource(input).replace(", runIfcIoSteps", "");
  source = replace(source,/^import \{ (?:ifc4x3Catalog|checkIfcValueDomainSteps|ifcNumber) \}[^\n]*\n(?:import \{ (?:ifc4x3Catalog|checkIfcValueDomainSteps|ifcNumber) \}[^\n]*\n){2}/m,"");
  source = replace(source,"type SourceEdit = {",`type SourceScalarValidator = (ifcType: string, value: IfcValue, control: IfcIoControl) => Promise<boolean>;
type SourceEdit = {`);
  source = replace(source,"expected?: ReadonlyMap<number,IfcValue>): Promise<boolean>","expected?: ReadonlyMap<number, IfcValue>, validateScalar?: SourceScalarValidator): Promise<boolean>");
  source = replace(source,/^ {10}try \{\n +for \(const value of \[before\.value\.items\[0\]![\s\S]*?^ {10}\}\n {10}catch \(error\) \{[\s\S]*?^ {10}\}/m,`          if (!validateScalar ||
              !await validateScalar(before.value.name, before.value.items[0]!, reader.control) ||
              !await validateScalar(replacement.value.name, replacement.value.items[0]!, reader.control)) return false;`);
  source = replace(source,"requested: SourcePlan, original: IfcIoControl = {}): Promise<SourceEdit[] | undefined>","requested: SourcePlan, original: IfcIoControl = {}, validateScalar?: SourceScalarValidator): Promise<SourceEdit[] | undefined>");
  return replace(source,"requested.typedPropertySlots?.get(id),expected))","requested.typedPropertySlots?.get(id), expected, validateScalar))");
}

export function scopedScalarApp(input: string): string {
  let source = replace(input,"async function exportModel(current: Model, control: OperationControl): Promise<Blob> {",`async function validateSourceScalar(ifcType: string, value: IfcValue, control: IfcIoControl): Promise<boolean> {
  try {
    await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog, { kind: "named", name: ifcType }, value), control, "source-property-domain");
    return ifcType !== "IFCPOSITIVELENGTHMEASURE" || ifcNumber(value) > 0;
  } catch (error) {
    control.signal?.throwIfAborted();
    if (error instanceof Error && error.message.startsWith("ifc-domain-")) return false;
    throw error;
  }
}

async function exportModel(current: Model, control: OperationControl): Promise<Blob> {`);
  return replace(source,"inspectIfc4x3Source(decoded, plan, control)","inspectIfc4x3Source(decoded, plan, control, validateSourceScalar)");
}
