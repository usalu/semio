/** 📐️ Checks the SVG of the 10 × 10 rectangle built from an empty document. */
import { SaxesParser } from "saxes";

export function verifyBuiltRectangleSvgV1({ filename, content }: { filename: string; content: Uint8Array }, signal: AbortSignal): void {
  signal.throwIfAborted();
  if (filename !== "drawing.svg") throw Error(`Unexpected file ${filename}`);
  const parser = new SaxesParser({ xmlns: true });
  const paths: string[] = [];
  parser.on("opentag", tag => {
    if (tag.local === "path") paths.push((tag.attributes.d?.value.match(/[A-Za-z]|[-+]?(?:\d+(?:\.\d*)?|\.\d+)/g) ?? []).join(" "));
  });
  parser.write(new TextDecoder("utf-8", { fatal: true }).decode(content)).close();
  if (paths.length !== 1 || paths[0] !== "M 0 0 L 10 0 L 10 10 L 0 10 Z") throw Error(`The SVG does not hold the built rectangle (${paths.join(" | ")})`);
}
