/** 🛟️ The website keeps earlier copies of a document: the page says whether a load worked, and tells the person when an
 * earlier copy took the place of one that did not open. */
import type { PersistenceBinding } from "@semio-tech/framework/backbone";
import { isBrowserFolderPathV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";
export type RecoveryPorts = Readonly<{ fetch: (input: string, init?: RequestInit) => Promise<Response>; storage: Pick<Storage, "getItem" | "setItem">; locale: string }>;

/** 📁️ Selects only a real folder whose server owns recovery; browser documents recover locally. */
export function recoveryFolderV1(bindings: readonly PersistenceBinding[]): Extract<PersistenceBinding, { kind: "folder" }> | undefined {
  return bindings.find((binding): binding is Extract<PersistenceBinding, { kind: "folder" }> => binding.kind === "folder" && !isBrowserFolderPathV1(binding.path));
}

const address = (route: "opened" | "failed" | "cancelled" | "aside", path: string, documentId: string): string => `/semio-backbone/${route}?uri=${encodeURIComponent(`folder://${path}`)}&documentId=${encodeURIComponent(documentId)}`;

/** 🗣️ The notice, with the time the failed copy was set aside. */
export function recoveryNoticeV1(locale: string, at: number): string {
  const time = (language: string) => new Intl.DateTimeFormat(language, { hour: "2-digit", minute: "2-digit" }).format(at);
  return localizedLabelTextV1({ en: `The last change could not be restored (${time("en-GB")}). Everything before it was.`, de: `Die letzte Änderung konnte nicht wiederhergestellt werden (${time("de-DE")}). Alles davor ist wiederhergestellt.` }, locale);
}

/** ✅️ Confirms a load and returns the notice to show once for every copy that was set aside since the person was last told. */
export async function confirmOpenedV1(ports: RecoveryPorts, path: string, documentId: string): Promise<string | null> {
  await ports.fetch(address("opened", path, documentId), { method: "POST" });
  const reply = await ports.fetch(address("aside", path, documentId));
  if (!reply.ok) return null;
  const latest = Math.max(0, ...((await reply.json()) as readonly { readonly at: number }[]).map((row) => row.at));
  const seen = `semio.recovery-told.${path}/${documentId}`;
  if (latest <= Number(ports.storage.getItem(seen) ?? 0)) return null;
  ports.storage.setItem(seen, String(latest));
  return recoveryNoticeV1(ports.locale, latest);
}

/** ⏹️ Reports a load the person cancelled: nothing is set aside and nothing counts as opened. */
export async function reportCancelledOpenV1(ports: Pick<RecoveryPorts, "fetch">, path: string, documentId: string): Promise<void> {
  await ports.fetch(address("cancelled", path, documentId), { method: "POST" });
}

/** ❌️ Reports a load that failed, so the next page start opens an earlier copy. */
export async function reportFailedOpenV1(ports: Pick<RecoveryPorts, "fetch">, path: string, documentId: string): Promise<void> {
  await ports.fetch(address("failed", path, documentId), { method: "POST" });
}
