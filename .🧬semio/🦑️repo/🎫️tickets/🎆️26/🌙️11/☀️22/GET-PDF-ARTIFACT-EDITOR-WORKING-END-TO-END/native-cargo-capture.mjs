/** 🧾 Requires a successful native capture to identify the held overlay. */
export function nativeCargoCaptureMatchesV1(result, sourceRoot) {
  return result?.sourceRoot === sourceRoot && result?.exit?.status === 0 && result?.exit?.signal === null;
}
