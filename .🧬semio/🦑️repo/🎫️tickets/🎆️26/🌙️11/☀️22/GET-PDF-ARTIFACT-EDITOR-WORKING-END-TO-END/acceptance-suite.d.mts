/** 🧹️ Removes inherited journey controls before applying one suite's explicit environment. */
export function acceptanceSuiteEnvironmentV1(inherited: Readonly<Record<string, string | undefined>>, overrides: Readonly<Record<string, string>>): Record<string, string | undefined>;
