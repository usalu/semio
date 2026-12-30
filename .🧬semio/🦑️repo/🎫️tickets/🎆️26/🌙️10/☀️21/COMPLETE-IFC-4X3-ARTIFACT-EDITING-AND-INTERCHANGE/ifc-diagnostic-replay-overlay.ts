import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";

export const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const preimage="2f12ce466208e5225fc10299f21499675eeed106771d8941cc64908bff20c97a";
export function diagnosticReplaySource(source:string):string {
  const replace=(anchor:string,replacement:string)=>{
    if(source.split(anchor).length!==2)throw Error("diagnostic replay anchor: "+anchor.slice(0,100));
    source=source.replace(anchor,replacement);
  };
  replace('function showEdit(current: Model, history: IfcEditHistory, event: IfcEditEvent | undefined, diagnosticTextOnly = false): void {',"function diagnosticMetadataDiff(current: Model, diff: IfcDiff): boolean {\n  const changes = diff.entities;\n  if (diff.fileDescription || diff.fileSchema || changes?.added?.length || changes?.removed?.length) return false;\n  return (changes?.modified ?? []).every(({ id, diff: change }) => {\n    const { args } = change;\n    if (change.name !== undefined || change.complex !== undefined || !args?.modified?.length || args.added?.length || args.removed?.length) return false;\n    const entity = current.entities.get(String(id));\n    const property = current.propertyById.get(id);\n    return args.modified.every(({ index, value }) => {\n      if (entity && (value.kind === \"string\" || value.kind === \"unset\")) {\n        for (const slot of entity.fields.values()) if (slot.index === index) return true;\n      }\n      if (!property || property.index !== index) return false;\n      const scalar = property.quantity ? value : value.kind === \"typedValue\" && value.value.name === property.type && value.value.items.length === 1 ? value.value.items[0] : undefined;\n      return propertyScalar(property.kind, scalar) !== undefined;\n    });\n  });\n}\n\nfunction showEdit(current: Model, history: IfcEditHistory, event: IfcEditEvent | undefined): void {");
  replace('if(event&&diagnosticTextOnly)reauthorizeDiagnostic(current,previousEdit);','if (event && diagnosticMetadataDiff(current, event.diff) && diagnosticMetadataDiff(current, event.inverse)) reauthorizeDiagnostic(current, previousEdit);');
  replace('showEdit(current, history, event, true);','showEdit(current, history, event);');
  replace('showEdit(current, history, edit, true);','showEdit(current, history, edit);');
  replace('if(["set","setLongName","setTag","setObjectType","setDescription","setPrivateLabel","setPrivateScalar"].includes(command.kind))reauthorizeDiagnostic(current,previousEdit);','reauthorizeDiagnostic(current, previousEdit);');
  return source;
}
export function register():void {
  const original=readFileSync(app,"utf8");
  if(createHash("sha256").update(original).digest("hex")!==preimage)throw Error("R165 diagnostic replay preimage changed");
  const source=diagnosticReplaySource(original);
  plugin({name:"diagnostic-replay",setup(build){build.onLoad({filter:/app[.]ts$/},({path})=>path===app?{contents:source,loader:"ts",resolveDir:dirname(app)}:undefined);}});
}
