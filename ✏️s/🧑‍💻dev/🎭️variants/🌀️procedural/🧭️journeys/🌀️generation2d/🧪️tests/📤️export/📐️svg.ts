/** 📐️ Verifies the edited Demo against the shared mounted SVG fixture. */
import { SaxesParser } from "saxes";
import fixture from "../../../../../../🧩️composition/🧪️tests/🖼️generation2d-mounted-svg/🔣️.json" with { type: "json" };

export function verifyEditedDemoSvgV1({ filename, content }: { filename: string; content: Uint8Array }, signal: AbortSignal): void {
  signal.throwIfAborted();
  const edited = fixture.steps.find(step => step.action === "apply");
  if (filename !== "drawing.svg" || !edited) throw Error("Expected the Generation 2D Demo drawing");
  const width = edited.width;
  const { height, margin } = fixture;
  const namespace = "http://www.w3.org/2000/svg";
  const parser = new SaxesParser({ xmlns: true });
  const commands: string[][] = [];
  let page: number[] | undefined;
  parser.on("opentag", tag => {
    if (!page) {
      if (tag.local !== "svg" || tag.uri !== namespace) throw Error("The SVG document has an invalid root");
      page = ["width", "height"].map(name => Number(tag.attributes[name]?.value));
    }
    if (tag.local === "path" && tag.uri === namespace) {
      commands.push(tag.attributes.d?.value.match(/[A-Za-z]|[-+]?(?:\d+(?:\.\d*)?|\.\d+)/g) ?? []);
    }
  });
  parser.write(new TextDecoder("utf-8", { fatal: true }).decode(content)).close();
  if (page?.[0] !== width + 2 * margin || page?.[1] !== height + 2 * margin) throw Error("The SVG viewport differs from the edited Demo");
  const expected = ["M", "0", "0", "L", String(width), "0", "L", String(width), String(height), "L", "0", String(height), "Z"];
  if (commands.length !== 1 || commands[0]?.join(" ") !== expected.join(" ")) throw Error("The SVG path differs from the edited Demo rectangle");
}
