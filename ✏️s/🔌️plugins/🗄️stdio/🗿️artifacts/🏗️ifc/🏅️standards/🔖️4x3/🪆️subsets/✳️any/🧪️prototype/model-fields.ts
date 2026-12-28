import { ifcAttributeDeclarations } from "../🧬️schema/📚️catalog/🟦️.ts";
import type { IfcEntity, IfcValue } from "../🧬️schema/📸️snapshot/🟦️.ts";

/** 📍 Resolve one explicit argument by the released IFC declaration. */
export function declaredField(entity: IfcEntity, name: string) {
  const attributes = ifcAttributeDeclarations(entity.name) ?? [];
  const index = attributes.findIndex(attribute => attribute.name.toUpperCase() === name && !attribute.derived);
  return { index, value: entity.args[index], domain: attributes[index]?.typeExpr };
}

/** 🔎 Visit serialized values and complex constituents without copying aggregate storage. */
export function* entityValues(entity: IfcEntity): Generator<IfcValue> {
  const parts = [entity.args, ...(entity.complex?.map(part => part.args) ?? [])];
  for (const root of parts) {
    const stack = [root.values()];
    while (stack.length) {
      const step = stack.at(-1)!.next();
      if (step.done) {
        stack.pop();
        continue;
      }
      const value = step.value;
      yield value;
      if (value.kind === "aggregate") stack.push(value.value.values());
      if (value.kind === "typedValue") stack.push(value.value.items.values());
    }
  }
}
