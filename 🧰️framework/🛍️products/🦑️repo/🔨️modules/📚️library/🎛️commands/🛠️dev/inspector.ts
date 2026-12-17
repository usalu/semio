/** 🔍 Selects a configured MCP server for the Inspector. */
export function inspectorServerV1(segments: readonly string[]): "repo" | "semio" | null {
  if (segments.length === 1 && segments[0] === "repo") return "repo";
  if (segments.length === 2 && segments[0] === "inspector" && segments[1] === "os") return "semio";
  return null;
}

/** ⚙️ Validates the configured stdio target and its environment. */
export function inspectorConfigV1(value: unknown): { type: "stdio"; command: string; args: string[]; env: Record<string, string> } {
  if (!value || typeof value !== "object" || Array.isArray(value)) throw Error("Invalid semio MCP configuration");
  const config = value as Record<string, unknown>;
  if (config.type !== "stdio" || typeof config.command !== "string" || !config.command || !Array.isArray(config.args) || !config.args.every((arg) => typeof arg === "string")) throw Error("Invalid semio MCP configuration");
  const env = config.env === undefined ? {} : config.env;
  if (!env || typeof env !== "object" || Array.isArray(env) || !Object.values(env).every((entry) => typeof entry === "string")) throw Error("Invalid semio MCP environment");
  return { type: "stdio", command: config.command, args: config.args, env: env as Record<string, string> };
}

/** 📍 Locates the native bootstrap's pinned Node executable. */
export function inspectorNodePathV1(platform: string, version: string, home: string, env: Record<string, string | undefined>, join: (...parts: string[]) => string): string {
  if (!/^\d+\.\d+\.\d+$/.test(version)) throw Error("A pinned Node version is required");
  if (platform === "win32") {
    if (!env.LOCALAPPDATA) throw Error("LOCALAPPDATA is required for Node provisioning");
    return join(env.LOCALAPPDATA, "semio", "node", `v${version}`, "node.exe");
  }
  if (platform !== "darwin" && platform !== "linux") throw Error(`Unsupported Node platform: ${platform}`);
  return join(env.XDG_DATA_HOME || join(home, ".local", "share"), "semio", "node", `v${version}`, "bin", "node");
}
