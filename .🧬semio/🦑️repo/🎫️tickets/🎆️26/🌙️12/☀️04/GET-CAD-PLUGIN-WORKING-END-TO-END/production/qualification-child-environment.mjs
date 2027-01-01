const gateVariables = new Set([
  "CAD_ACTION_INTERACTION_WITNESS",
  "CAD_CANCEL_FIXTURE", "CAD_CANCEL_WAIT_PROGRESS",
  "CAD_EXPECTED_INDEX_SHA256", "CAD_EXPECTED_PACKED_SHA256", "CAD_EXPECTED_RELEASE",
  "CAD_IMPORT_VERIFY_ONLY", "CAD_NATIVE_STATIC_SITE", "CAD_PREVIEW_CONFIRM_DIAGNOSTIC",
  "CAD_PREVIEW_HOPS", "CAD_REQUIRE_EMPTY_NEW", "CAD_REQUIRE_EXTENSIONS",
  "CAD_REQUIRE_EXTENSION_AUTOLOAD", "CAD_STRESS_ARCHIVE", "CAD_STRICT_ROUNDTRIP",
  "CAD_VERIFY_TOUCH_TARGETS", "EXPECT", "FRESH_DUPLICATE", "FROM", "KEEP", "LIST",
  "ONLY", "PANEL", "PART", "PROFILE", "SELECT", "SHOT", "SKIP", "VERIFY_RELOAD",
]);

const productionDefaults = {
  CAD_REQUIRE_EMPTY_NEW: "1",
  CAD_PREVIEW_HOPS: "0",
  CAD_PREVIEW_CONFIRM_DIAGNOSTIC: "0",
};

/** 🧹 Isolates production gates from inherited diagnostic modes and suite filters. */
export function qualificationChild([runtime, ...args], inherited, strict, overrides) {
  if (!strict) return {command: [runtime, ...args], env: {...inherited, ...overrides}};
  const toolEnv = Object.fromEntries(
    Object.entries(inherited).filter(([key]) => !gateVariables.has(key.toUpperCase())),
  );
  return {
    command: [runtime, "--no-env-file", ...args],
    env: {...toolEnv, ...productionDefaults, ...overrides},
  };
}
