/** 🧭️ Checks whether a shell panel address names the resolved dock path and side. */
export function agentPanelPathMatchesV1(side: string, anchor: string, requested: readonly string[], resolved: readonly string[] | undefined): boolean {
  const allowed = side === "left" ? anchor.endsWith("left") || anchor === "left-middle"
    : side === "right" ? anchor.endsWith("right") || anchor === "right-middle"
    : side === "top" ? anchor.startsWith("top-")
    : side === "bottom" && anchor.startsWith("bottom-");
  return allowed && requested.length > 0 && resolved !== undefined && resolved.length === requested.length && resolved.every((part, index) => part === requested[index]);
}
