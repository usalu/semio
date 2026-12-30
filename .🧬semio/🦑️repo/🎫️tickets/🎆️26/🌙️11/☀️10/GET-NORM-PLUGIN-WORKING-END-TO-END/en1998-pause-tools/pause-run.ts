const { STEPS, sequence } = await import(`${process.env.X}/om/build-pause-copy.ts`);
import { mkdtempSync } from "node:fs"; import { tmpdir } from "node:os"; import { join } from "node:path";
const [root, from, to] = process.argv.slice(2) as [string, string, string];
if (!root.startsWith(process.env.X!)) throw new Error("only in the scratch folder");
const at = (id: string) => STEPS.findIndex((s: any) => s.id === id);
const done = new Set<string>(STEPS.slice(0, at(from)).map((s: any) => s.id));
const states = sequence(STEPS.slice(at(from), at(to) + 1), { root, go: false, scratch: mkdtempSync(join(tmpdir(), "en1998-pause-")), slots: {} }, done, (l: string) => console.log(l.slice(0, 700)));
