/** 🔬️ Example `refusal`: the leaf names its slug and the printed document ships real content. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { ID } from "../../🟦️.ts";

const text = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../🖼️assets/🚫️.refusal.semio"), "utf8");

test("the leaf id is the slug", () => expect(ID).toBe("refusal"));

test("the document names the artifact kind", () => expect(text).toContain("fixture.neutral-host-fixture.snapshot-refusal"));
