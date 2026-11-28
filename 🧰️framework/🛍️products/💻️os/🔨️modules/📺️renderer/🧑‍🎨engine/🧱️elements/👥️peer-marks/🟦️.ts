import { peerOverlayLabels, presenceColorCss } from "@semio-tech/framework/replication";
import type { TablePeerMark } from "@semio-tech/ui-react";

/** 👥️ Peer marks of one interaction domain, read from the presence roster alone: every other peer's selected and hovered ids become one localized, accessible mark per peer and target, whatever window the peer looks at (a table row has no camera view, so the window-view matching of the canvas overlay does not apply).
 * @see ../👕️canvas-presence/🟦️.tsx */
export type PeerMarkSourceV1 = {
  readonly actor: string;
  readonly label?: string;
  readonly color?: number;
  readonly interaction?: { readonly domains: readonly { readonly domain: string; readonly selected: readonly string[]; readonly hovered: readonly string[] }[] };
};

/** 👥️ One mark plus the numeric palette slot of its peer (the twin shells paint the same slot). */
export type PeerMarkV1 = TablePeerMark & { readonly slot: number };

/** 👥️ The marks per target id for `domain`: selection first, then hover, in roster order; the local actor and peers without that domain contribute nothing. A peer that selects and hovers one target carries its selection only. */
export function peerMarksByTargetV1(roster: readonly PeerMarkSourceV1[], myActor: string | null, domain: string | undefined, locale: string | undefined): Readonly<Record<string, readonly PeerMarkV1[]>> {
  if (domain === undefined || myActor === null) return {};
  const labels = peerOverlayLabels(locale);
  const marks: Record<string, PeerMarkV1[]> = {};
  for (const kind of ["selection", "hover"] as const) {
    for (const peer of roster) {
      if (peer.actor === myActor) continue;
      const name = peer.label ?? peer.actor;
      for (const entry of peer.interaction?.domains ?? []) {
        if (entry.domain !== domain) continue;
        for (const id of kind === "selection" ? entry.selected : entry.hovered) {
          const list = (marks[id] ??= []);
          if (kind === "hover" && list.some((mark) => mark.actor === peer.actor && mark.kind === "selection")) continue;
          list.push({ slot: peer.color ?? 0, actor: peer.actor, label: name, kind, color: presenceColorCss(peer.color), description: kind === "selection" ? labels.selection(name) : labels.hover(name) });
        }
      }
    }
  }
  return marks;
}
