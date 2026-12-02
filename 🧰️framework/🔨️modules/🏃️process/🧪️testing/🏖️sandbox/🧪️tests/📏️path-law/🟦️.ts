import { expect, test } from "bun:test";
import { join } from "node:path";
import protocol from "../../🔣️.json" with { type: "json" };
import { createTestSandboxV1, type TestSandboxProtocolV1 } from "../../🟦️.ts";
import { requireCargoSelectedPathEnvelopeV1 } from "../../../../📦️artifacts/🏗️native-build/📏️path-envelope/🟦️.ts";

const declared = protocol as unknown as TestSandboxProtocolV1;
const units = ["nat_dependency", "nat_fixture", "build_script_build"].map(name => ({ packageName: name, name, platform: "", profileName: "dev", kind: "library", operation: "build" }));

test("the path law: the deepest native build directory keeps every Cargo compiler path within 256 characters at the longest allowed sandbox root on posix and win32", () => {
  const worst = "x".repeat(declared.layout.maximumRootLength);
  for (const flavor of ["posix", "win32"] as const) {
    const directory = [worst, ...declared.layout.deepestBelowRoot].join(flavor === "win32" ? "\\" : "/");
    expect(() => requireCargoSelectedPathEnvelopeV1(directory, units, flavor), flavor).not.toThrow();
  }
  expect(() => requireCargoSelectedPathEnvelopeV1([worst + "xxxx", ...declared.layout.deepestBelowRoot].join("/"), units, "posix")).toThrow("exceeds 256");
});

test("the path law: a real sandbox of this host stays within the root budget and its deepest native build directory within 256 characters", () => {
  const sandbox = createTestSandboxV1({ route: declared.layout.deepestBelowRoot[1]!, reclaim: false });
  try {
    expect(sandbox.root.length).toBeLessThanOrEqual(declared.layout.maximumRootLength);
    const paths = requireCargoSelectedPathEnvelopeV1(join(sandbox.root, ...declared.layout.deepestBelowRoot), units);
    expect(Math.max(...paths.map(path => path.length))).toBeLessThanOrEqual(256);
  } finally { sandbox.dispose(); }
});
