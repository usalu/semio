/** 📦 Checks successor source owns all retained-label runtime imports. */
import { expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { dirname, isAbsolute, resolve } from "node:path";
import { r364PortableOwnedSource } from "./ifc-r364-portable-owned.ts";

test("the complete R364 source overlay resolves local imports without ticket or host paths", async () => {
  const sources = await r364PortableOwnedSource();
  expect(sources.size).toBe(10);
  let relocated = 0;
  for (const [file, text] of sources) {
    for (const match of text.matchAll(/^(?:import|export)\s+(?:.*?\sfrom\s*)?["']([^"']+)["']/gmu)) {
      const path = match[1]!;
      expect(isAbsolute(path) || path.includes("🎫️tickets")).toBe(false);
      if (!path.startsWith(".")) continue;
      const resolved = resolve(dirname(file), path);
      expect(sources.has(resolved) || existsSync(resolved)).toBe(true);
      if (resolved.endsWith("/held-label-session.ts") ||
          resolved.endsWith("/held-label-equivalence.ts") ||
          resolved.endsWith("/held-label-source.ts")) relocated++;
    }
  }
  expect(relocated).toBe(4);
});
