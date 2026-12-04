import { describe, expect, it, spyOn } from "bun:test";
import { pluginRuntimeTestDependenciesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🟦️.tsx";
import { registerSettleContinuationsTests } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔂️settle-continuations/🟦️.tsx";
import { registerTypedOperationCompletionTests } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📯️typed-operation-completion/🟦️.tsx";

const runner = { describe, expect, it, vi: { spyOn } } as unknown as Parameters<typeof registerSettleContinuationsTests>[0];
const dependencies = pluginRuntimeTestDependenciesV1();
await registerSettleContinuationsTests(runner, dependencies);
await registerTypedOperationCompletionTests(runner, dependencies);
