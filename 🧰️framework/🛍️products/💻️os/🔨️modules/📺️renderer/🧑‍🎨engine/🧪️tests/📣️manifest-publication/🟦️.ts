import { expect, test } from "bun:test";
import { createManifestPublication } from "../../🧱️elements/🔌️PluginRuntime/🧩️module-loader/manifest-publication.ts";

test("publication owns one registration until disposal completes", () => {
  let registered = 0, released = 0;
  const publication = createManifestPublication(() => { registered++; return () => { released++; }; });
  publication.publish();
  publication.publish();
  expect(registered).toBe(1);
  publication.beginDispose();
  expect(released).toBe(0);
  expect(() => publication.publish()).toThrow();
  publication.release();
  publication.release();
  expect(released).toBe(1);
});

test("a failed registration remains retryable", () => {
  let attempts = 0;
  const publication = createManifestPublication(() => { if (++attempts === 1) throw new Error("failed"); return () => {}; });
  expect(() => publication.publish()).toThrow("failed");
  publication.publish();
  expect(attempts).toBe(2);
});

test("disposal before publication never registers", () => {
  let registered = 0;
  const publication = createManifestPublication(() => { registered++; return () => {}; });
  publication.beginDispose();
  publication.release();
  expect(() => publication.publish()).toThrow();
  expect(registered).toBe(0);
});
