export function exactSpaceCreateArtifactArgs(value: unknown): boolean {
  if (!value || typeof value !== "object" || Array.isArray(value)) return false;
  const manifest = (value as Record<string, unknown>).manifest;
  if (!manifest || typeof manifest !== "object" || Array.isArray(manifest)) return false;
  const apps = (manifest as Record<string, unknown>).apps;
  if (!Array.isArray(apps) || apps.length > 32_768) return false;
  const matches: unknown[] = [];
  let visited = 0;
  for (const app of apps) {
    if (!app || typeof app !== "object" || Array.isArray(app)) return false;
    const commands = (app as Record<string, unknown>).commands;
    if (commands === undefined) continue;
    if (!Array.isArray(commands) || (visited += commands.length) > 32_768) return false;
    for (const command of commands) {
      if (command && typeof command === "object" && !Array.isArray(command) && (command as Record<string, unknown>).id === "createArtifact") matches.push(command);
    }
  }
  if (matches.length !== 1) return false;
  const args = (matches[0] as Record<string, unknown>).args;
  return Array.isArray(args) && args.length === 2 && args.every((arg, index) => arg && typeof arg === "object" && !Array.isArray(arg) && (arg as Record<string, unknown>).id === ["name", "kindChoice"][index]);
}

