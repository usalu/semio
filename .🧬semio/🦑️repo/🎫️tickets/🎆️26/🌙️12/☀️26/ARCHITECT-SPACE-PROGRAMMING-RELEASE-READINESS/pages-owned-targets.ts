/** 📦️ The authored catalog dependency followed by its generator for a verified standalone cohort. */
export const PUBLISHED_CATALOG_TARGETS_V1 = ["@semio-tech/s-dev-composition:generate-stdio-format-claims", "@semio-tech/s-dev-composition:generate"] as const;

/** 🎯️ Admits one known owner after its separate prerequisite receipts have been checked. */
export function pagesOwnedTargetV1(target: string, extra: readonly string[] = []): string[] {
 return ["--tool=semio", "run", target, "--exclude-dependencies", "--parallel=1", "--language=en", ...extra];
}
