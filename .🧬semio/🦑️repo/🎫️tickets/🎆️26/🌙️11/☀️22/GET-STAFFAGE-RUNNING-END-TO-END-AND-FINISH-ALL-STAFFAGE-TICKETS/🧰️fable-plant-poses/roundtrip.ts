/** 🔁 Says for each asset file whether reading and writing it unchanged gives the same bytes: bun roundtrip.ts <asset json>... */
import { read, serialise } from "./text.ts";

for (const file of process.argv.slice(2)) {
  const { doc, style, text } = read(file);
  const again = serialise(doc, style);
  let at = 0;
  while (at < text.length && text[at] === again[at]) at++;
  console.log(`${again === text ? "same" : "DIFFERS"} ${JSON.stringify(style)} ${file.split("/").at(-2)}${again === text ? "" : ` at ${at}: ${JSON.stringify(text.slice(at - 30, at + 40))} / ${JSON.stringify(again.slice(at - 30, at + 40))}`}`);
}
