type HostIngressAvailability = Readonly<{ signed: boolean; current: boolean; ingresses: readonly string[] }>;
type SignedBrowserMount = Readonly<{
  current(): boolean;
  identity: { windowKindId: string };
  retained: { windows: ReadonlyMap<string, unknown>; actions: { crossOriginalMedia?: unknown } };
}>;

const originalMedia: HostIngressAvailability = { signed: true, current: true, ingresses: ["original-media"] };

/** 🔑 Checks the declared host requirement against the current owner. */
export function commandHostIngressAvailableV1(definition: object | null | undefined, owner: HostIngressAvailability | null): boolean {
  const required = definition && "requiredHostIngress" in definition ? definition.requiredHostIngress : undefined;
  return required === undefined || (required === "original-media" && owner?.signed === true && owner.current && owner.ingresses.includes(required));
}

/** 📂 Admits original media on an exact signed browser mount with a painted window and published crossing. */
export function browserCommandHostIngressV1(lookup: () => SignedBrowserMount | null): HostIngressAvailability | null {
  try {
    const actor = lookup();
    return actor?.current() && actor.retained.windows.has(actor.identity.windowKindId) &&
      typeof actor.retained.actions.crossOriginalMedia === "function" ? originalMedia : null;
  } catch { return null; }
}
