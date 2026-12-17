/** 🔐️ Refuses a prototype cohort for the published Norm route gate. */
export function assertReleaseNormRoutesV1(mode: string): void {
  if (mode !== "release") throw new Error("Norm release routes require repo run @semio-tech/semio-tech-play:test-release-norm-routes --configuration=release");
}
