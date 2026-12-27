export function activeOptionLabel(): string | null {
  const active = document.activeElement?.getAttribute("aria-activedescendant");
  return active ? document.getElementById(active)?.textContent?.trim() ?? null : null;
}
