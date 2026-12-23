/** 🔀️ Session side of extension routing, twin of `🦀️.rs`: which session a request belongs to, and which extensions hear its claims and its close. */

export const EXTENSION_CLAIMS_CAPABILITY = "extension.claims";
export const EXTENSION_SESSION_CAPABILITIES: readonly string[] = ["evaluate", "tessellate", EXTENSION_CLAIMS_CAPABILITY];
/** 🔕️ The request id of a fire-and-forget invocation. */
export const EXTENSION_NOTIFICATION_REQUEST = 0n;

export function extensionSession(pluginId: string, instanceId: number): string {
  return `${pluginId.replace(/["\\\u0000-\u001f\u007f-\u009f]/g, "_")}#${instanceId}`;
}

/** ✍️ Writes `session` as the first member of a session capability's request object; other requests pass unchanged. */
export function stampExtensionSession(capability: string, request: string, session: string): string {
  if (!EXTENSION_SESSION_CAPABILITIES.includes(capability) || !request.startsWith("{")) return request;
  const members = request.slice(1);
  return `{"session":"${session}"${members.trimStart().startsWith("}") ? "" : ","}${members}`;
}

export function extensionReleaseRequest(session: string): string {
  return stampExtensionSession(EXTENSION_CLAIMS_CAPABILITY, `{"handles":[]}`, session);
}

/** 📨️ Sends one request to one extension; the answer is dropped. */
export type ExtensionDeliveryV1 = (capability: string, request: string) => Promise<unknown>;

/** 🗺️ The extensions each session reached, with the door to each that outlives the requester. */
export class ExtensionSessions {
  private readonly reached = new Map<string, Map<string, ExtensionDeliveryV1>>();

  note(session: string, extensionId: string, deliver: ExtensionDeliveryV1): void {
    const targets = this.reached.get(session) ?? new Map<string, ExtensionDeliveryV1>();
    this.reached.set(session, targets.set(extensionId, deliver));
  }

  targets(session: string): string[] {
    return [...(this.reached.get(session)?.keys() ?? [])].sort();
  }

  /** 🔕️ Delivers one request to the named extension, or to every extension the session reached when unnamed. */
  async notify(session: string, extensionId: string, capability: string, request: string): Promise<void> {
    const stamped = stampExtensionSession(capability, request, session);
    const targets = this.reached.get(session);
    const addressed = extensionId === "" ? this.targets(session) : [extensionId];
    await Promise.all(addressed.map((target) => targets?.get(target)?.(capability, stamped).catch((error: unknown) => console.warn(`[os-shell] extension notification ${capability} for ${target} failed`, error))));
  }

  async close(session: string): Promise<void> {
    if (!this.reached.has(session)) return;
    const released = this.notify(session, "", EXTENSION_CLAIMS_CAPABILITY, `{"handles":[]}`);
    this.reached.delete(session);
    await released;
  }
}

/** 🏠️ The sessions of this host realm. */
export const hostExtensionSessions = new ExtensionSessions();
