import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🧫️fixtures/causal-core.json";

const readToml = async (path: string) => Bun.TOML.parse(await Bun.file(new URL(path, import.meta.url)).text()) as any;

test("causal facade, core, feature and lock graph stay aligned", async () => {
  const valid = new Ajv().compile({
    type: "object", required: ["facade", "core", "feature", "workspaceMember", "runtime"],
    properties: {
      facade: { const: "semio-framework-replication-causal" }, core: { const: "semio-framework-replication-causal-core" },
      feature: { const: "history-limit" }, workspaceMember: { type: "string", minLength: 1 },
      runtime: { type: "array", minItems: 7, uniqueItems: true, items: { type: "string" } }
    }, additionalProperties: false
  });
  expect(valid(fixture)).toBe(true);
  const facade = await readToml("../📦️packages/🦀️rust/Cargo.toml");
  const core = await readToml("../🧬️core/📦️packages/🦀️rust/Cargo.toml");
  const workspace = await readToml("../../../../Cargo.toml");
  const rootLock = await readToml("../../../../../Cargo.lock");
  const frameworkLock = await readToml("../../../../Cargo.lock");
  const stdioLock = await readToml("../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock");
  const puzzleLock = await readToml("../../../../../✏️s/🔌️plugins/🧩️puzzle/Cargo.lock");
  expect(facade.package.name).toBe(fixture.facade);
  expect(core.package.name).toBe(fixture.core);
  expect(facade.features[fixture.feature]).toContain(`${fixture.core}/${fixture.feature}`);
  expect(workspace.workspace.members).toContain(fixture.workspaceMember);
  for (const lock of [rootLock, frameworkLock, stdioLock, puzzleLock]) {
    const facadePackage = lock.package.find((item: any) => item.name === fixture.facade);
    const corePackage = lock.package.find((item: any) => item.name === fixture.core);
    expect(facadePackage.dependencies).toContain(fixture.core);
    for (const dependency of fixture.runtime) expect(corePackage.dependencies).toContain(dependency);
  }
  const root = await Bun.file(new URL("../📦️packages/🦀️rust/🦀️.rs", import.meta.url)).text();
  expect(root).toContain("pub use semio_framework_replication_causal_core::*;");
});

test("history fold rejection laws remain owned by the test companion", async () => {
  const birth = await Bun.file(new URL("../🔀️transition/🔁️fold/🏗️birth/🎟️original/🦀️.rs", import.meta.url)).text();
  const companion = await Bun.file(new URL("../🔀️transition/🧪️tests/🥣️companion/🦀️.rs", import.meta.url)).text();
  const law = await Bun.file(new URL("../🔀️transition/🔁️fold/🏗️birth/🎟️original/🧪️tests/🚫️rejection/🦀️.rs", import.meta.url)).text();
  expect(companion).toContain("mod original_rejection_laws;");
  expect(birth).not.toContain("mod rejection_laws;");
  for (const field of ["COPY", "CAPACITY", "RELEASE"]) {
    expect(birth).toContain(`TEST_BATCH_ITEM_${field}_BYTES`);
    expect(law).toContain(`TEST_BATCH_ITEM_${field}_BYTES`);
  }
  expect(law).toContain("actual_rejection_takes_the_same_cause_only_after_closed_control_and_qualified_receiving");
  expect(law).toContain("batched_original_steps_account_every_allocation_and_equal_the_one_item_fold");
});
