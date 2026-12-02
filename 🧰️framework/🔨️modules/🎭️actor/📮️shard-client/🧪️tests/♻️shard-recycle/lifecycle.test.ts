import { describe, expect, it } from "bun:test";
import { fileURLToPath } from "node:url";
import { shardClientTestDependenciesV1 } from "../../🟦️.ts";
import { createShardClientSettlementTestKit } from "../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️shardclient-reserved-response-settlement/🧰️settlement-test-kit/🟦️.ts";
import { registerCapturedInstanceLifecycleTests } from "../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️shardclient-reserved-response-settlement/🔒️captured-instance-lifecycle/🟦️.ts";

const source = new URL("../../🟦️.ts", import.meta.url);
const selected = (name: string, run: () => void | Promise<void>) => { if (name === "sends an admitted close and exact acknowledgement once while polling pending receipts") it(name, run); };
registerCapturedInstanceLifecycleTests(createShardClientSettlementTestKit({ describe, expect, it: selected, vi: {} } as never, shardClientTestDependenciesV1(), { directory: fileURLToPath(new URL(".", source)), url: source.href }));
