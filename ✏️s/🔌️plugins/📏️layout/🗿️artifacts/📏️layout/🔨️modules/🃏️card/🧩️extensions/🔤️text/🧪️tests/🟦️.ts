import assert from "node:assert/strict";
import MarkdownIt from "markdown-it";
import wrapAnsi from "wrap-ansi";
import { test } from "bun:test";
import markdown from "../🧫️fixtures/🔣️markdown.json";
import parsed from "../🧫️fixtures/🔣️parsed.json";
import wrapped from "../🧫️fixtures/🔣️wrapped.json";

/** 🧾️ Spells markdown-it's tokens the way the card's parser dumps its blocks. */
export function dump(source: string): string {
  const lines: string[] = [];
  const lists: { number: number | null }[] = [];
  let quote = 0;
  let marker: string | null = null;
  let heading = "";
  const emit = (kind: string, runs: [string, string][]) => lines.push(`q${quote} l${kind.startsWith("h") ? 0 : lists.length} ${kind} ${runs.map(([flags, text]) => `${flags}:${text}`).join("‖")}`);
  for (const token of new MarkdownIt("commonmark").parse(source, {})) {
    if (token.type === "blockquote_open") quote++;
    else if (token.type === "blockquote_close") quote--;
    else if (token.type === "bullet_list_open") lists.push({ number: null });
    else if (token.type === "ordered_list_open") lists.push({ number: Number(token.attrGet("start") ?? 1) });
    else if (token.type === "bullet_list_close" || token.type === "ordered_list_close") lists.pop();
    else if (token.type === "list_item_open") {
      const list = lists.at(-1)!;
      marker = list.number === null ? "-" : `${list.number++}.`;
    } else if (token.type === "heading_open") heading = token.tag;
    else if (token.type === "inline") {
      const runs: [string, string][] = [];
      let bold = 0;
      let italic = 0;
      const push = (text: string, code = false) => {
        const flags = `${bold ? "b" : ""}${italic ? "i" : ""}${code ? "c" : ""}`;
        if (!text) return;
        if (runs.at(-1)?.[0] === flags) runs.at(-1)![1] += text;
        else runs.push([flags, text]);
      };
      const walk = (children: typeof token.children) => {
        for (const child of children ?? []) {
          if (child.type === "strong_open") bold++;
          else if (child.type === "strong_close") bold--;
          else if (child.type === "em_open") italic++;
          else if (child.type === "em_close") italic--;
          else if (child.type === "softbreak") push(" ");
          else if (child.type === "hardbreak") push("⏎");
          else if (child.type === "code_inline") push(child.content, true);
          else if (child.type === "image") walk(child.children);
          else if (child.type === "text" || child.type === "text_special") push(child.content);
        }
      };
      walk(token.children);
      emit(heading || marker || "p", runs);
      heading = "";
      marker = null;
    }
  }
  return lines.join("\n");
}

/** 📃️ Greedy wrapping of single-width text by wrap-ansi. */
export function wrap(input: string): string {
  const at = input.indexOf("|");
  return wrapAnsi(input.slice(at + 1).replace(/ +/g, " "), Number(input.slice(0, at)), { hard: true });
}

test("markdown-it reads every case as the card does", () => {
  for (const [name, source] of Object.entries(markdown)) assert.equal((parsed as Record<string, string>)[name], dump(source), name);
});

test("wrap-ansi breaks every case as the card does", () => {
  for (const [input, expected] of Object.entries(wrapped)) assert.equal(expected, wrap(input), input);
});
