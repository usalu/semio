/** 🧭️ Checks whether a shell panel address names the resolved dock path at its anchor. */
export function agentPanelPathMatchesV1(requestedAnchor: string, anchor: string, requested: readonly string[], resolved: readonly string[] | undefined): boolean {
  return requestedAnchor === anchor && requested.length > 0 && resolved !== undefined && resolved.length === requested.length && resolved.every((part, index) => part === requested[index]);
}
