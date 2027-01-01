import type { PluginManifest } from "@semio-tech/framework";
import { resolveManifestApp } from "../../../../../../../../../🔨️modules/🛂️manifest/🧺️action-sets/🟦️.ts";

const list = (value: unknown): readonly unknown[] => Array.isArray(value) ? value : [];
const field = (value: unknown, key: string): unknown => value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>)[key] : undefined;

/** 🪪️ Admits the sender only for a manifest with a bounded declared file-taking action. */
export function hasWgpuNaturalFileActionV1(manifest: PluginManifest): boolean {
  return manifest.apps.some(candidate => {
    const app = resolveManifestApp(manifest, candidate);
    const verbs = [...list(app.actions), ...list(app.windowKinds).flatMap(kind => list(field(kind, "actions"))), ...list(app.commands), ...list(app.modes).flatMap(mode => list(field(mode, "commands")))];
    const seen = new Set<string>();
    return verbs.some(verb => {
      const id = field(verb, "id");
      if (typeof id !== "string" || seen.has(id)) return false;
      seen.add(id);
      const defaults = new Map<string, unknown>();
      for (const argument of list(field(verb, "args"))) {
        const name = field(argument, "id");
        if (typeof name === "string") defaults.set(name, field(argument, "default"));
      }
      const accept = defaults.get("fileAccept"), media = defaults.get("fileMediaType"), maximum = defaults.get("fileMaximumBytes");
      return typeof accept === "string" && accept.split(",").some(entry => /^\.[a-z0-9]+$/u.test(entry.trim().toLowerCase()))
        && typeof media === "string" && typeof maximum === "number" && Number.isFinite(maximum) && maximum >= 1;
    });
  });
}
