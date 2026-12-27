import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️generation-channel.json" with { type: "json" };

export type NativeGenerationChannelV1 = Readonly<{
  schema: typeof schema.properties.schema.const;
  port: number;
  capability: string;
}>;

export const nativeGenerationBootstrapLimit = schema.$defs.Policy.const.maximumBootstrapBytes;

/** 🔐️ Creates the private bootstrap frame read by one native child from its owned auxiliary descriptor. */
export function encodeNativeGenerationChannelV1(port: number, capability: string): string {
  const value: NativeGenerationChannelV1 = { schema: schema.properties.schema.const, port, capability };
  if (validateJsonSchemaSubset(schema, value).length) throw Error("Closed native generation bootstrap required");
  const frame = JSON.stringify(value);
  if (Buffer.byteLength(frame, "utf8") > nativeGenerationBootstrapLimit) throw Error("Native generation bootstrap exceeds its byte limit");
  return frame;
}
