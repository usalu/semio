/** 🎞️ `Effect::RequestMediaFrames` at the actor boundary, driven from `🧫️fixtures/🎞️media-frames-request/🔣️.json`: every field a host samples a video with survives the decode, and nothing is dropped with a warning. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { wireEffectToFriendly } from "../../../🎭️actor/🖼️wire-turn/🟦️.ts";

interface WireCase {
  readonly id: string;
  readonly effect: { readonly tag: string; readonly val: unknown };
  readonly friendly: { readonly requestMediaFrames: Record<string, unknown> };
}

/** 🧪️ The whole law, callable without vitest. */
export function testMediaFramesRequestContract(): void {
  const fixture = JSON.parse(readFileSync(new URL("../🧫️fixtures/🎞️media-frames-request/🔣️.json", import.meta.url), "utf8")) as { readonly wireCases: readonly WireCase[] };
  const warnings: string[] = [];
  const consoleWarn = console.warn;
  console.warn = (...parts: readonly unknown[]): void => void warnings.push(parts.map(String).join(" "));
  try {
    for (const row of fixture.wireCases) assert.deepEqual(wireEffectToFriendly(row.effect, (bytes) => [...bytes]), row.friendly, row.id);
  } finally {
    console.warn = consoleWarn;
  }
  assert.deepEqual(warnings, []);
}

if (import.meta.vitest) import.meta.vitest.it("🎞️ keeps a media frame request whole across the actor boundary", testMediaFramesRequestContract);
