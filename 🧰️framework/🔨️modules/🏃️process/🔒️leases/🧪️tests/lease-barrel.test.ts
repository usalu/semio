/** 🔒️ The lease barrel exposes real ownership and timeout contracts. */
import { expect, test } from "bun:test";
import { ResourceLeaseTimeoutErrorV1, leaseInvocationChainV1, otherLeaseHoldersV1 } from "../🟦️.ts";
import { leaseHolderOfV1 } from "../🧭️order/🟦️.ts";

test("the public lease owner loads and retains typed timeout custody", () => {
  const error = new ResourceLeaseTimeoutErrorV1({ directory: "/lease", resource: "test", mode: "exclusive" }, 250);
  expect(error.code).toBe("SEMIO_LEASE_TIMEOUT");
  expect(error.directory).toBe("/lease");
  expect(error.resource).toBe("test");
  expect(error.waitedMilliseconds).toBe(250);
  expect(typeof leaseInvocationChainV1).toBe("function");
  expect(leaseHolderOfV1("/nonexistent-lease-test","test","exclusive")).toBeUndefined();
  expect(typeof otherLeaseHoldersV1).toBe("function");
});
