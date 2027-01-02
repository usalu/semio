import type { StagedArgs, StagedValue } from "@semio-tech/framework/manifest/staging";
import { packInt, packUInt, type PackValue } from "@semio-tech/framework/packs";

const packed = new WeakMap<object, { readonly args: Record<string, PackValue>; readonly requiresPack: boolean }>();
/** 📦️ Borrows integer carriers minted from the same admitted publication. */
export function publishedPackArgs(value: unknown): Record<string, PackValue> | undefined { return value !== null && typeof value === "object" ? packed.get(value)?.args : undefined; }

/** 🔒️ Identifies an admitted publication whose exact numeric types require the actor Pack transport. */
export function publishedArgsRequirePack(value: unknown): boolean { return value !== null && typeof value === "object" && packed.get(value)?.requiresPack === true; }

const maximumSafeInteger = BigInt(Number.MAX_SAFE_INTEGER);
const maximumUnsigned = (1n << 64n) - 1n;
const minimumSigned = -(1n << 63n);
const maximumSigned = -minimumSigned - 1n;
function object(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === "object" && [Object.prototype, null].includes(Object.getPrototypeOf(value));
}
function array(value: unknown): value is unknown[] {
  return Array.isArray(value) && value.length <= 4096 && Reflect.ownKeys(value).length === value.length + 1 && Array.from({ length: value.length }, (_, index) => {
    const field = Object.getOwnPropertyDescriptor(value, String(index));
    return !!field?.enumerable && "value" in field;
  }).every(Boolean);
}
/** 🧬️ Reads tagged staged values and keeps wide integers as decimal text in the JSON-shaped view and exact integers in Pack. */
export function decodePublishedArgs(input: unknown): StagedArgs | undefined {
  if (!object(input)) return;
  let remaining = 4096;
  let requiresPack = false;
  const read = (value: unknown, depth: number): [StagedValue, PackValue] => {
    if (--remaining < 0 || depth > 64) throw new Error("staging.value-limit");
    if (value === null || typeof value === "boolean" || typeof value === "string") return [value, value];
    if (array(value)) {
      if (value.length !== 2 || typeof value[0] !== "string") throw new Error("staging.value-tag");
      const [tag, payload] = value;
      if (tag === "list") {
        if (!array(payload)) throw new Error("staging.value-list");
        const items = payload.map(item => read(item, depth + 1));
        return [Object.freeze(items.map(item => item[0])) as unknown as StagedValue, Object.freeze(items.map(item => item[1]))];
      }
      if (typeof payload !== "string") throw new Error("staging.value-number");
      if (tag === "uint" || tag === "int") {
        const valid = tag === "uint" ? /^(0|[1-9][0-9]{0,19})$/u : /^(0|-?[1-9][0-9]{0,18})$/u;
        if (!valid.test(payload)) throw new Error("staging.value-integer");
        const integer = BigInt(payload);
        if (tag === "uint" ? integer > maximumUnsigned : integer < minimumSigned || integer > maximumSigned) throw new Error("staging.value-width");
        const safe = integer >= -maximumSafeInteger && integer <= maximumSafeInteger;
        if (!safe || tag === "int" && integer >= 0n) requiresPack = true;
        return [safe ? Number(integer) : payload, tag === "uint" ? packUInt(integer) : packInt(integer)];
      }
      if (tag === "float" && /^[0-9a-f]{16}$/u.test(payload)) {
        const bytes = new DataView(new ArrayBuffer(8));
        bytes.setBigUint64(0, BigInt("0x" + payload));
        const number = bytes.getFloat64(0);
        if (!Number.isFinite(number)) throw new Error("staging.value-float");
        if (Number.isInteger(number)) requiresPack = true;
        return [number, number];
      }
      throw new Error("staging.value-tag");
    }
    if (!object(value)) throw new Error("staging.value-object");
    const result: Record<string, StagedValue> = Object.create(null);
    const wire: Record<string, PackValue> = Object.create(null);
    for (const key of Reflect.ownKeys(value)) {
      if (typeof key !== "string") throw new Error("staging.value-key");
      const field = Object.getOwnPropertyDescriptor(value, key);
      if (!field?.enumerable || !("value" in field)) throw new Error("staging.value-field");
      const [plain, typed] = read(field.value, depth + 1);
      result[key] = plain;
      wire[key] = typed;
    }
    return [Object.freeze(result), Object.freeze(wire)];
  };
  try {
    const [plain, wire] = read(input, 0);
    const args = plain as StagedArgs;
    packed.set(args, { args: wire as Record<string, PackValue>, requiresPack });
    return args;
  } catch { return; }
}
