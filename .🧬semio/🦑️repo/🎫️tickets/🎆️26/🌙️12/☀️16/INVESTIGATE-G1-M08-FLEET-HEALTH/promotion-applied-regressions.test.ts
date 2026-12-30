import {join} from "node:path";
process.env.SEMIO_TEST_ARTIFACT_DIR=join(import.meta.dir,"🗑️generated");
await import("./promotion-capacity-order.test.ts");
await import("./stage-demand.test.ts");
await import("./stage-holder.test.ts");
await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🧪️tests/due.test.ts");
await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🧪️tests/cancellation.test.ts");
await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🧪️tests/exact-source.test.ts");
await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🧪️tests/group-retry.test.ts");
