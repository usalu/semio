/** 🔬️ markdown-it, an independent CommonMark reader, reads the Writer text of the neutral hub fixture as the same structure. */
import assert from "node:assert/strict";
import MarkdownIt from "markdown-it";
import fixture from "../🧫️fixtures/🔣️semio-hubs.json" with { type: "json" };

type Token = ReturnType<MarkdownIt["parse"]>[number];
type Node = unknown[];

function runs(tokens: Token[]): [string, string][] {
  const out: [string, string][] = [];
  const marks: string[] = [];
  const push = (text: string, extra?: string): void => {
    if (!text) return;
    const key = [...marks, ...(extra ? [extra] : [])].sort((a, b) => order(a) - order(b)).join(" ");
    const last = out.at(-1);
    if (last && last[1] === key) last[0] += text;
    else out.push([text, key]);
  };
  const order = (mark: string): number => (mark === "bold" ? 0 : mark === "italic" ? 1 : mark === "code" ? 2 : 3);
  const drop = (name: string): void => void marks.splice(marks.findLastIndex((mark) => mark.startsWith(name)), 1);
  for (const token of tokens) {
    if (token.type === "text") push(token.content);
    else if (token.type === "code_inline") push(token.content, "code");
    else if (token.type === "softbreak" || token.type === "hardbreak") push("\n");
    else if (token.type === "strong_open") marks.push("bold");
    else if (token.type === "em_open") marks.push("italic");
    else if (token.type === "link_open") marks.push(`link=${token.attrGet("href")}`);
    else if (token.type === "strong_close") drop("bold");
    else if (token.type === "em_close") drop("italic");
    else if (token.type === "link_close") drop("link");
  }
  return out;
}

function outline(markdown: string): Node[] {
  const root: Node[] = [];
  const stack: Node[][] = [root];
  let heading = 0;
  const top = (): Node[] => stack[stack.length - 1]!;
  for (const token of new MarkdownIt("commonmark").parse(markdown, {})) {
    if (token.type === "heading_open") heading = Number(token.tag.slice(1));
    else if (token.type === "heading_close") heading = 0;
    else if (token.type === "inline") top().push(heading ? ["heading", heading, runs(token.children ?? [])] : ["paragraph", runs(token.children ?? [])]);
    else if (token.type === "fence") top().push(["code", token.info || null, token.content.replace(/\n$/, "")]);
    else if (token.type === "bullet_list_open" || token.type === "ordered_list_open") {
      const items: Node[] = [];
      top().push(["list", token.type === "ordered_list_open", items]);
      stack.push(items);
    } else if (token.type === "list_item_open") {
      const blocks: Node[] = [];
      top().push(blocks);
      stack.push(blocks);
    } else if (token.type === "blockquote_open") {
      const blocks: Node[] = [];
      top().push(["quote", blocks]);
      stack.push(blocks);
    } else if (token.type === "bullet_list_close" || token.type === "ordered_list_close" || token.type === "list_item_close" || token.type === "blockquote_close") stack.pop();
  }
  return root;
}

export function testWriterSemioHubMarkdown(): number {
  assert.deepEqual(outline(fixture.document.markdown), fixture.document.outline);
  const paragraphs = outline(fixture.textRuns.markdown).map((node) => node[1] as [string, string][]);
  const joined = paragraphs.flatMap((paragraph, index) => (index ? [["\n\n", ""], ...paragraph] : paragraph));
  assert.deepEqual(joined, fixture.textRuns.runs);
  console.log("Writer hub markdown oracle checks=2");
  return 2;
}

if (import.meta.main) testWriterSemioHubMarkdown();
