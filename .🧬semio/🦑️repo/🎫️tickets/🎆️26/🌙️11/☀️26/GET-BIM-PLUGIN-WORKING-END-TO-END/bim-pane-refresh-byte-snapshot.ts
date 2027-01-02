
const typedArrayPrototype = Object.getPrototypeOf(Uint8Array.prototype);

function ownPaneViewBytes(value: unknown, maximum: number): Uint8Array | null {
  if (!(value instanceof Uint8Array)) return null;
  try {
    const buffer = Reflect.get(typedArrayPrototype, "buffer", value);
    const length = Reflect.get(typedArrayPrototype, "byteLength", value);
    if (!(buffer instanceof ArrayBuffer) || length > maximum) return null;
    return new Uint8Array(value);
  } catch {
    return null;
  }
}
