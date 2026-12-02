import {expect,test} from "bun:test";
import {requireNoCargoProfileEnvironmentV1} from "../../🟦️.ts";

test("an ambient Cargo profile variable is refused by name, while unset values and other Cargo variables pass", () => {
  expect(() => requireNoCargoProfileEnvironmentV1({CARGO_PROFILE_DEV_DEBUG: "0", CARGO_PROFILE_DEV_SPLIT_DEBUGINFO: "off", CARGO_INCREMENTAL: "0"})).toThrow("Cargo profile environment belongs to issued consumption: unset CARGO_PROFILE_DEV_DEBUG, CARGO_PROFILE_DEV_SPLIT_DEBUGINFO");
  expect(() => requireNoCargoProfileEnvironmentV1({CARGO_PROFILE_DEV_DEBUG: undefined, CARGO_INCREMENTAL: "0", CARGO_TARGET_DIR: "/t"})).not.toThrow();
});
