/** 🔬️ Example `demo`: the leaf names its slug and the printed document ships real content. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { ID } from "../../🟦️.ts";

const text = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../🖼️assets/🎬️.collection"), "utf8");

test("the leaf id is the slug", () => expect(ID).toBe("demo"));

test("the document is the collection dsl", () => expect(text.startsWith("schema=s.collection")).toBe(true));
