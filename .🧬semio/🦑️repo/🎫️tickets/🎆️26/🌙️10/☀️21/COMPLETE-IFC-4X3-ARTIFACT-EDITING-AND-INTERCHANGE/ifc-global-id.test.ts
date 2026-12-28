import { expect, test } from "bun:test";
import { fromByteArray } from "base64-js";
import { ifcGlobalId } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/global-id.ts";
import vector from "./ifc-global-id.json";

test("the IFC GlobalId matches the published example and independent base64 grouping", () => {
  const alphabet = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";
  const base64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  const reference = (uuid: string) => {
    const bytes = Buffer.from(uuid.replaceAll("-", ""), "hex");
    const last = [...fromByteArray(bytes.subarray(1))].map(character => alphabet[base64.indexOf(character)]).join("");
    return alphabet[bytes[0]! >> 6]! + alphabet[bytes[0]! & 63]! + last;
  };
  expect(ifcGlobalId(vector.uuid)).toBe(vector.globalId);
  for (const uuid of [vector.uuid, "00000000-0000-0000-0000-000000000000", "ffffffff-ffff-ffff-ffff-ffffffffffff", crypto.randomUUID()]) {
    expect(ifcGlobalId(uuid)).toBe(reference(uuid));
  }
});
