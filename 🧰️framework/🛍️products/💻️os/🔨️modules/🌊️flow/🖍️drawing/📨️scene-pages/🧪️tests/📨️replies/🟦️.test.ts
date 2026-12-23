/** 📨️ Law: a lost, repeated or late page reply never leaves a drawing on "reading", and every reader of the scene arms the deadline. An independent model of the reader answers the shared cases. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

type Step = "revise" | { answer: number } | { expire: number };
type Case = { name: string; steps: Step[]; asked: number[]; state: string; exports: number };
const json = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fixture = json("../../🧫️fixtures/📨️replies.json") as { retries: number; pages: string[]; cases: Case[] };

function run(steps: Step[]) {
  const requests = [{ page: 0, attempt: 0 }];
  let held: number | undefined = 0;
  let attempt = 0;
  let refused = false;
  let current = true;
  let awaited = 1;
  let exports = 0;
  const ask = (page: number) => requests.push({ page, attempt });
  for (const step of steps) {
    if (step === "revise") {
      current = false;
      continue;
    }
    const expired = "expire" in step;
    const request = requests["expire" in step ? step.expire : step.answer]!;
    if (!current) {
      if (held !== undefined && held < fixture.pages.length) held = undefined;
    } else if (expired) {
      if (!refused && held === request.page && attempt === request.attempt) {
        if (attempt < fixture.retries) {
          attempt += 1;
          ask(held);
        } else refused = true;
      }
    } else if (held === request.page) {
      held += 1;
      attempt = 0;
      refused = false;
      if (held < fixture.pages.length) ask(held);
    }
    if (!current || refused || held === fixture.pages.length) {
      exports += awaited;
      awaited = 0;
    }
  }
  const state = held === undefined ? "forgotten" : held === fixture.pages.length ? "complete" : "refused";
  return { asked: requests.map((request) => request.page), state, exports };
}

test("the shared cases follow their schema", () => {
  const validate = new Ajv2020({ strict: false }).compile(json("../../🧫️fixtures/🧬️.json"));
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
});

for (const { name, steps, asked, state, exports } of fixture.cases) {
  test(name, () => expect(run(steps)).toEqual({ asked, state, exports }));
}

const root = new URL("../../../../../../../../../", import.meta.url);
const generation = "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const app = "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/";
/** 👓️ Every source that sends a page request: editor, viewer, export and the flow play app. */
const readers = [generation + "✏️editor/🧵️retained-commands/🦀️.rs", generation + "👁️viewer/🌐️flow-eval/👷️work.rs", generation + "✏️editor/📤️svg-file/🦀️.rs", app + "🧮️evaluation/📤️job.rs", app + "📬️resolve/🧵️job.rs"];

test("every reader of the scene arms a deadline for its page requests", () => {
  for (const reader of readers) {
    const source = readFileSync(fileURLToPath(new URL(reader, root)), "utf8");
    expect(source, reader).toMatch(/scene_read_deadlines\(|drawing_scene_deadline\(/);
  }
});
