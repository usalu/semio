import { parseDirectorySessionAuthorityJsonV1 } from "@semio-tech/framework/directory/io/text/session-authority-v1";
import { isLocalSessionTokenV1 } from "@semio-tech/framework-os/modules/directory/local-session/broker/schema";

type AuthorPorts = Readonly<{
  issue: (sequence: number) => Promise<unknown>;
  readSession: (token: string) => Promise<Readonly<{ status: number; body: string }>>;
  grantAuthor: (email: string) => Promise<Readonly<{
    status: number;
    json: { events?: readonly { body?: { kind?: string; spaceId?: string; userId?: string; role?: string } }[] } | null;
  }>>;
}>;

export type SignedLayoutBrowserAuthorV1 = Readonly<{ token: string; userId: string; expiresAt: number }>;

/** 🪪️ Grants the verified local browser principal access and renews its session under the same identity. */
export async function bindSignedLayoutBrowserAuthorV1(spaceId: string, ports: AuthorPorts): Promise<SignedLayoutBrowserAuthorV1> {
  const observe = async (sequence: number) => {
    const token = await ports.issue(sequence);
    if (typeof token !== "string" || !isLocalSessionTokenV1(token)) throw Error("Exact Layout browser capability required");
    const response = await ports.readSession(token);
    if (response.status !== 200) throw Error("Layout browser session refused");
    const authority = parseDirectorySessionAuthorityJsonV1(response.body);
    if (authority.sessionKind !== "development-local" || authority.expiresAt <= Date.now()) {
      throw Error("Live local Layout browser authority required");
    }
    return { token, authority };
  };

  const initial = await observe(2);
  const grant = await ports.grantAuthor(initial.authority.email);
  const events = grant.json?.events;
  const memberships = Array.isArray(events) ? events.filter(row => row?.body?.kind === "member.upserted") : [];
  const member = memberships[0]?.body;
  if (grant.status !== 202 || memberships.length !== 1 || member?.spaceId !== spaceId ||
      member.userId !== initial.authority.userId || member.role !== "author") {
    throw Error("Exact Layout browser author grant required");
  }

  const renewed = await observe(3);
  if (renewed.token === initial.token || renewed.authority.userId !== initial.authority.userId ||
      renewed.authority.email !== initial.authority.email ||
      renewed.authority.sessionBindingSha256 === initial.authority.sessionBindingSha256) {
    throw Error("Renewed Layout browser authority changed identity");
  }
  return Object.freeze({ token: renewed.token, userId: renewed.authority.userId, expiresAt: renewed.authority.expiresAt });
}
