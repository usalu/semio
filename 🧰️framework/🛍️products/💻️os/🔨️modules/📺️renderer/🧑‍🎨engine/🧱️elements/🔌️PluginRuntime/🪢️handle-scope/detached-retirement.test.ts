import { expect, it } from "vitest";
import { PluginHandleRetirementError } from "./detached-retirement.ts";

it.each([true, false])("preserves retryable=%s across aggregate retirement failure", retryable => {
  const failure = new Error("release");
  const error = new PluginHandleRetirementError([failure], retryable);
  expect(error.errors).toEqual([failure]);
  expect(error.retryable).toBe(retryable);
});
