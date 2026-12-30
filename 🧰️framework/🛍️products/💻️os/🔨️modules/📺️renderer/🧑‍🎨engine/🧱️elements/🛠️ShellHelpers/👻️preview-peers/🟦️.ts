import { useShellScopeOptional } from "@semio-tech/ui-react";

export type PreviewChannel = string | { readonly controllerId: string };
type HitTest = (clientX: number, clientY: number) => boolean;
const channels = new WeakMap<object, Map<string, PreviewChannel>>();

/** 🪟️ Panes in a shell share controller previews even when other shells reuse their names. */
export function usePreviewChannel(controllerId: string): PreviewChannel {
  const owner = useShellScopeOptional()?.rootRef;
  if (!owner) return controllerId;
  let peers = channels.get(owner);
  if (!peers) channels.set(owner, peers = new Map());
  let channel = peers.get(controllerId);
  if (!channel) peers.set(controllerId, channel = { controllerId });
  return channel;
}

/** 🎯️ Register only the current mount of each pane within its controller. */
export function createPreviewHosts() {
  const channels = new Map<PreviewChannel, Map<string, HitTest>>();
  return {
    register(channel: PreviewChannel, hostId: string, hitTest: HitTest) {
      let hosts = channels.get(channel);
      if (!hosts) channels.set(channel, hosts = new Map());
      const mounted: HitTest = (x, y) => hitTest(x, y);
      hosts.set(hostId, mounted);
      return () => {
        if (hosts.get(hostId) !== mounted) return;
        hosts.delete(hostId);
        if (!hosts.size) channels.delete(channel);
      };
    },
    containsPoint(channel: PreviewChannel, clientX: number, clientY: number): boolean {
      const hosts = channels.get(channel);
      if (hosts) for (const hit of hosts.values()) if (hit(clientX, clientY)) return true;
      return false;
    },
  };
}
