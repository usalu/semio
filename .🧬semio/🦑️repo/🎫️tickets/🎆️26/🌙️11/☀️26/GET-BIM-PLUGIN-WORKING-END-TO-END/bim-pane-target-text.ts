
const forbiddenTargetControl = /[\x00-\x1f\x7f]/;

/** 🎯 Accepts a target identity using the native guest's UTF-8 byte and control-byte rules. */
export function paneWireTarget(value: unknown, maximum: number): value is string {
  return typeof value === "string" && !forbiddenTargetControl.test(value) && paneWireText(value, maximum);
}
