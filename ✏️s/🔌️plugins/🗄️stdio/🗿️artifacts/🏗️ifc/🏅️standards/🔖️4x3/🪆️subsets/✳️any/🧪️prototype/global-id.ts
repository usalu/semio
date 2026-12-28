const digits = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";

/** 🆔 Encode the 128-bit UUID in the IFC GlobalId alphabet with its leading pad bits. */
export function ifcGlobalId(uuid: string): string {
  const hex = uuid.replaceAll("-", "");
  if (!/^[0-9a-f]{32}$/iu.test(hex)) throw new Error("An IFC GlobalId requires a UUID");
  let value = BigInt("0x" + hex);
  let result = "";
  for (let index = 0; index < 22; index++, value >>= 6n) result = digits[Number(value & 63n)]! + result;
  return result;
}

export function newIfcGlobalId(): string {
  return ifcGlobalId(crypto.randomUUID());
}
