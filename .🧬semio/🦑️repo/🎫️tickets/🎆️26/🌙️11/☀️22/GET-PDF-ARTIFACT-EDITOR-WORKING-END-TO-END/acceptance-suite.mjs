/** 🧹️ Removes inherited journey controls before applying one suite's explicit environment. */
export function acceptanceSuiteEnvironmentV1(inherited, overrides) {
 const result = { ...inherited };
 for (const key of ["ONLY", "HISTORY_WIRE", "ACT_WAIT_MS", "INSERT_WAIT_MS", "CLICK_MODE", "PDF_OPEN_BOUND_MS", "PDF_SAVE_BOUND_MS", "PDF_PROTECTED_FIXTURE", "PDF_PROTECTED_PASSWORD", "PDF_PROTECTED_VERIFY_SAVE", "PDF_JOURNEY_DEVICE"]) delete result[key];
 return { ...result, ...overrides };
}
