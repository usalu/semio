import {writeIfcStepValue} from "../🚪️io/step-values.ts";
import {parseScalarDraft} from "./earlier-property-scalar-ui.ts";
import { validateLabelPayload } from "../../../../../🔎️details/✏️edit/private_label.ts";
import { IfcEditHistory, type Ifc4x3Mutation, type IfcEditEvent } from "../🧬️schema/🧬️mutations/🟦️.ts";
import type { IfcSnapshot } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcIoControl } from "../🚪️io/control.ts";
import type { EditionEdit } from "./edition.ts";

type Ifc4x3Command = { kind: "mutation"; mutation: Ifc4x3Mutation } | { kind: "undo" } | { kind: "redo" };
const invalidCommand = () => new Error("Invalid IFC local draft command");

function commandRecord(value: unknown): Record<string, unknown> {
  if (!value || typeof value !== "object" || Object.getPrototypeOf(value) !== Object.prototype) throw invalidCommand();
  return value as Record<string, unknown>;
}

/** 🧾 Keep only the admitted operation needed to reconstruct each local history transition. */
export function commandsFromIfcHistory(events: readonly IfcEditEvent[]): Ifc4x3Command[] {
  return events.map(event => {
    if (event.kind !== "mutation") return { kind: event.kind };
    if (!event.mutation) throw invalidCommand();
    return { kind: "mutation", mutation: event.mutation };
  });
}

/** 🔁 Replay the exact local command order through the IFC4.3 transaction authority. */
export async function replayIfcDraft(snapshot: IfcSnapshot, commands: readonly unknown[], control: IfcIoControl): Promise<IfcEditHistory | undefined> {
  if (!commands.length) return undefined;
  const options = { signal: control.signal, onProgress: control.progress, yieldEvery: 256 };
  const history = await IfcEditHistory.create(snapshot, "persistedLocal", options);
  for (const [index, raw] of commands.entries()) {
    const command = commandRecord(raw);
    const keys = Object.keys(command);
    let result: IfcEditEvent | undefined;
    if (command.kind === "mutation" && keys.length === 2) {
      const mutation = commandRecord(command.mutation);
      if (typeof mutation.mutation !== "string") throw invalidCommand();
      result = await history.executeAsync(mutation as Ifc4x3Mutation, history.revision, options);
    } else if (command.kind === "undo" && keys.length === 1) {
      result = await history.undoAsync(history.revision, options);
    } else if (command.kind === "redo" && keys.length === 1) {
      result = await history.redoAsync(history.revision, options);
    } else {
      throw invalidCommand();
    }
    if (result?.revision !== index + 1) throw invalidCommand();
  }
  return history;
}

/** 🪪 Admit the small older-edition command envelope before crossing the worker boundary. */
export function readEditionDraftCommands(commands: readonly unknown[]): EditionEdit[] {
  return commands.map(raw => {
    const command = commandRecord(raw), keys=Reflect.ownKeys(command), descriptors=Object.getOwnPropertyDescriptors(command);if(keys.some(key=>typeof key!=="string"||!("value" in descriptors[key]!)||!descriptors[key]!.enumerable))throw invalidCommand();const size=keys.length;
    if(size===3&&(command.kind==="setColumnDepth"||command.kind==="setWallDepth")&&typeof command.product==="bigint"&&command.product>0n&&command.product<=18446744073709551615n&&typeof command.value==="string"&&command.value.length<=128&&/^(?:\d+\.\d*|\d*\.\d+)(?:[Ee][+-]?\d+)?$/.test(command.value)&&Number.isFinite(Number(command.value))&&Number(command.value)>0)return {kind:command.kind,product:command.product,value:command.value};
    if(size===5&&command.kind==="replaceOccurrenceMaterial"&&[command.product,command.relation,command.original,command.replacement].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)&&new Set([command.product,command.relation,command.original,command.replacement]).size===4)return{kind:"replaceOccurrenceMaterial",product:command.product as bigint,relation:command.relation as bigint,original:command.original as bigint,replacement:command.replacement as bigint};
    if(size===5&&command.kind==="setPrivateTypeMaterial"&&[command.type,command.relation,command.material].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)&&new Set([command.type,command.relation,command.material]).size===3&&typeof command.value==="string"){let value:string;try{value=validateLabelPayload({value:command.value},"IFC4")}catch{throw invalidCommand()}if(!value.trim()||[...value].length>255||new TextEncoder().encode(writeIfcStepValue({kind:"string",value}).slice(1,-1)).byteLength>32767)throw invalidCommand();return{kind:"setPrivateTypeMaterial",type:command.type as bigint,relation:command.relation as bigint,material:command.material as bigint,value}}
    if(size===5&&command.kind==="setPrivateMaterial"&&[command.product,command.relation,command.material].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)&&new Set([command.product,command.relation,command.material]).size===3&&typeof command.value==="string"){let value:string;try{value=validateLabelPayload({value:command.value},"IFC2X3")}catch{throw invalidCommand()}if(!value.trim()||new TextEncoder().encode(writeIfcStepValue({kind:"string",value}).slice(1,-1)).byteLength>32767)throw invalidCommand();return{kind:"setPrivateMaterial",product:command.product as bigint,relation:command.relation as bigint,material:command.material as bigint,value}}
    if(size===5&&command.kind==="setPrivateTypeLabel"&&[command.type,command.set,command.property].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)&&new Set([command.type,command.set,command.property]).size===3&&typeof command.value==="string"){let value:string;try{value=validateLabelPayload({value:command.value},"IFC4")}catch{throw invalidCommand()}return {kind:"setPrivateTypeLabel",type:command.type as bigint,set:command.set as bigint,property:command.property as bigint,value};}
    if (size === 6 && command.kind === "setPrivateLabel" && [command.product, command.set, command.relation, command.property].every(id => typeof id === "bigint" && id > 0n && id <= 18446744073709551615n) && new Set([command.product,command.set,command.relation,command.property]).size===4 && typeof command.value === "string") { let value: string; try { value=validateLabelPayload({value:command.value}); } catch { throw invalidCommand(); } return { kind: "setPrivateLabel", product: command.product as bigint, set: command.set as bigint, relation: command.relation as bigint, property: command.property as bigint, value }; }
    if(size===6&&command.kind==="forkIdentifier"&&[command.product,command.set,command.relation,command.property].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)&&new Set([command.product,command.set,command.relation,command.property]).size===4&&typeof command.value==="string"&&command.value.length<=32767&&command.value.isWellFormed()){const encoded=writeIfcStepValue({kind:"string",value:command.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw invalidCommand();return{kind:"forkIdentifier",product:command.product as bigint,relation:command.relation as bigint,set:command.set as bigint,property:command.property as bigint,value:command.value}}
    if(size===6&&command.kind==="setPrivateScalar"&&[command.product,command.set,command.relation,command.property].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)&&new Set([command.product,command.set,command.relation,command.property]).size===4){
      const record=commandRecord(command.value),keys=Reflect.ownKeys(record),descriptors=Object.getOwnPropertyDescriptors(record);
      if(keys.length!==2||keys.some(key=>typeof key!=="string"||!("value" in descriptors[key]!)||!descriptors[key]!.enumerable)||!keys.includes("kind")||!keys.includes("value"))throw invalidCommand();
      const value=record.kind==="boolean"&&typeof record.value==="boolean"?{kind:"boolean" as const,value:record.value}:record.kind==="logical"&&typeof record.value==="string"?parseScalarDraft("IFCLOGICAL",record.value):record.kind==="integer"&&typeof record.value==="string"?parseScalarDraft("IFCINTEGER",record.value):record.kind==="text"&&typeof record.value==="string"?parseScalarDraft("IFCTEXT",record.value):record.kind==="real"&&typeof record.value==="string"?parseScalarDraft("IFCREAL",record.value):record.kind==="quantity-area"&&typeof record.value==="string"?parseScalarDraft("IFCQUANTITYAREA",record.value):record.kind==="quantity-volume"&&typeof record.value==="string"?parseScalarDraft("IFCQUANTITYVOLUME",record.value):record.kind==="quantity-length"&&typeof record.value==="string"?parseScalarDraft("IFCQUANTITYLENGTH",record.value):record.kind==="positive-length"&&typeof record.value==="string"?parseScalarDraft("IFCPOSITIVELENGTHMEASURE",record.value):record.kind==="count"&&typeof record.value==="string"?parseScalarDraft("IFCCOUNTMEASURE",record.value):record.kind==="normalised-ratio"&&typeof record.value==="string"?parseScalarDraft("IFCNORMALISEDRATIOMEASURE",record.value):record.kind==="length"&&typeof record.value==="string"?parseScalarDraft("IFCLENGTHMEASURE",record.value):record.kind==="area"&&typeof record.value==="string"?parseScalarDraft("IFCAREAMEASURE",record.value):record.kind==="volume"&&typeof record.value==="string"?parseScalarDraft("IFCVOLUMEMEASURE",record.value):record.kind==="angle"&&typeof record.value==="string"?parseScalarDraft("IFCPLANEANGLEMEASURE",record.value):record.kind==="temperature"&&typeof record.value==="string"?parseScalarDraft("IFCTHERMODYNAMICTEMPERATUREMEASURE",record.value):record.kind==="mass"&&typeof record.value==="string"?parseScalarDraft("IFCMASSMEASURE",record.value):record.kind==="identifier"&&typeof record.value==="string"?parseScalarDraft("IFCIDENTIFIER",record.value):null;
      if(!value)throw invalidCommand();if(value.kind==="text"||value.kind==="identifier"){const encoded=writeIfcStepValue({kind:"string",value:value.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw invalidCommand();}
      return {kind:"setPrivateScalar",product:command.product as bigint,set:command.set as bigint,relation:command.relation as bigint,property:command.property as bigint,value};
    }
    if (size === 1 && (command.kind === "undo" || command.kind === "redo")) return { kind: command.kind };
    if (size === 2 && command.kind === "setFileName" && typeof command.value === "string") return { kind: "setFileName", value: command.value };
    if (size === 3 && command.kind === "setObjectType" && typeof command.id === "bigint" && command.id > 0n && typeof command.value === "string") return { kind: "setObjectType", id: command.id, value: command.value };
    if (size === 3 && command.kind === "setLongName" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) return { kind: "setLongName", id: command.id, value: command.value };
    if (size === 3 && command.kind === "setTag" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) return { kind: "setTag", id: command.id, value: command.value };
    if (size === 3 && command.kind === "setDescription" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) return { kind: "setDescription", id: command.id, value: command.value };
    if (size === 3 && command.kind === "set" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) {
      return { kind: "set", id: command.id, value: command.value };
    }
    throw invalidCommand();
  });
}
