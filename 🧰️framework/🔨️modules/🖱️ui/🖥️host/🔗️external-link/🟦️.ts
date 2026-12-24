/** 🔗️ The one rule for which addresses a shell opens outside itself, and the browser half of the opener.
 *
 * Twin of {@link ./🦀️.rs}; both are pinned by `../🧪️tests/🧫️fixtures/🔗️external-link/🔣️.json`.
 */

/** 📏️ Longest accepted address in UTF-8 bytes. */
export const EXTERNAL_LINK_MAX_BYTES = 2048;

/** 💬️ What a person is told when an address is refused or could not be opened. */
export const EXTERNAL_LINK_NOTICES_V1 = {
  refused: { en: "This link was not opened: only http and https addresses without a user name or password are allowed.", de: "Dieser Link wurde nicht geöffnet: Erlaubt sind nur http- und https-Adressen ohne Benutzername oder Passwort." },
  failed: { en: "The link could not be opened.", de: "Der Link konnte nicht geöffnet werden." },
} as const;

const FORBIDDEN = /[\p{Cc}\p{Cs}\p{White_Space}"<>\\]/u;
const ADDRESS = /^https?:\/\/([^/?#]*)/i;
const AUTHORITY = /^(?:\[([0-9A-Fa-f:.]+)\]|([A-Za-z0-9._-]+))(?::([0-9]{1,5}))?$/;

function isHostName(host: string): boolean {
  const labels = host.replace(/\.$/, "").split(".");
  if (!/[A-Za-z0-9]/.test(host)) return false;
  if (!/^(?:[0-9]+|0x[0-9a-f]*)$/i.test(labels[labels.length - 1]!)) return true;
  return labels.length === 4 && labels.every((label) => /^(?:0|[1-9][0-9]{0,2})$/.test(label) && Number(label) <= 255);
}

/** 🛂️ Whether `address` is an absolute `http`/`https` address without credentials within the length limit. */
export function isExternalLinkV1(address: string): boolean {
  if (new TextEncoder().encode(address).length > EXTERNAL_LINK_MAX_BYTES || FORBIDDEN.test(address)) return false;
  const authority = AUTHORITY.exec(ADDRESS.exec(address)?.[1] ?? "");
  if (!authority) return false;
  const [, v6, name, port] = authority;
  if (Number(port ?? 0) > 65535) return false;
  return v6 === undefined ? isHostName(name!) : URL.canParse(`http://[${v6}]/`);
}

/** 🌐️ Opens an accepted address in a new browsing context that gets no handle back; `false` when refused. */
export function openExternalLinkV1(address: string, open: (url: string, target: string, features: string) => unknown = (url, target, features) => window.open(url, target, features)): boolean {
  if (!isExternalLinkV1(address)) return false;
  open(address, "_blank", "noopener,noreferrer");
  return true;
}
