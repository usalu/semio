/** 🚦️ What one settled import operation means for the person who imported: it landed, a newer document overtook it so it
 * runs again, the program refused it and says why, or nothing confirmed it in time. A cancelled or superseded import asks nothing. */
export function importLandingV1<Fault extends Readonly<{ code: string }>>(
  completion: Readonly<{ fault?: Readonly<{ fault: Fault }> }> | null,
  abandoned: boolean,
  overtaken: (code: string) => boolean,
): Readonly<{ kind: "landed" }> | Readonly<{ kind: "overtaken"; code: string }> | Readonly<{ kind: "refused"; fault: Fault }> | Readonly<{ kind: "unconfirmed" }> {
  if (abandoned) return { kind: "landed" };
  if (completion === null) return { kind: "unconfirmed" };
  const fault = completion.fault?.fault;
  if (fault === undefined) return { kind: "landed" };
  return overtaken(fault.code) ? { kind: "overtaken", code: fault.code } : { kind: "refused", fault };
}
