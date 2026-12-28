import { realpathSync } from "node:fs";
import { withResourceLeases, type ResourceLeaseControl } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🔒️ Serializes publication of both descriptor forms for one physical owner across profiles. */
export function withDescriptorPairWriteV1<T>(directory: string, ownerRoot: string, signal: AbortSignal, control: ResourceLeaseControl | undefined, body: () => Promise<T>): Promise<T> {
  return withResourceLeases({ directory, signal, ...(control ? { control } : {}), resources: [{ resource: "artifact:" + realpathSync(ownerRoot), mode: "exclusive" }] }, body);
}
