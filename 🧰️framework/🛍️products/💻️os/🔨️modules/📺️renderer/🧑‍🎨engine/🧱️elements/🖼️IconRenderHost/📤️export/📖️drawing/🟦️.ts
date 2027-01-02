/** 📖️ The validated SVG subset shared by drawing exporters. */
export type DrawingAttributes = Readonly<Record<string, string>>;
export type DrawingElement = { readonly name: string; readonly attributes: DrawingAttributes; readonly children: DrawingElement[] };
export type DrawingPoint = readonly [number, number];
export type DrawingStep = { readonly command: "M" | "L"; readonly to: DrawingPoint } | { readonly command: "Q"; readonly control: DrawingPoint; readonly to: DrawingPoint } | { readonly command: "Z" };

/** 🔢️ Parse a finite drawing number. */
export function drawingNumber(value: string | undefined): number {
  const text = value?.trim();
  const number = Number(text);
  if (!text || !Number.isFinite(number)) throw new Error(`Drawing export: not a number: ${value}`);
  return number;
}

const NAMED: Readonly<Record<string, string>> = { black: "#000000", white: "#ffffff", gray: "#808080", grey: "#808080", red: "#ff0000", green: "#008000", blue: "#0000ff" };

/** 🎨️ Decode a supported drawing colour to RGB bytes. */
export function drawingColor(value: string): readonly [number, number, number] {
  const text = value.trim().toLowerCase();
  const rgb = /^rgb\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)$/.exec(text);
  const hex = /^#(?:([0-9a-f]{3})|([0-9a-f]{6}))$/.exec(NAMED[text] ?? text);
  const digits = hex?.[1] ? [...hex[1]].map((digit) => digit + digit).join("") : hex?.[2];
  const channels = rgb ? rgb.slice(1).map(Number) : digits ? [0, 2, 4].map((at) => Number.parseInt(digits.slice(at, at + 2), 16)) : undefined;
  if (!channels || channels.some((channel) => channel > 255)) throw new Error(`Drawing export: unsupported colour ${value}`);
  return [channels[0]!, channels[1]!, channels[2]!];
}

/** 🖊️ Decode the explicit absolute path commands emitted by the drawing renderer. */
export function* drawingPath(data: string): Generator<DrawingStep, void> {
  const tokens = data.matchAll(/[A-Za-z]|[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?/g);
  let end = 0;
  const token = () => {
    const { value: match } = tokens.next();
    const start = match?.index ?? data.length;
    if (start !== end && !/^[\s,]*$/.test(data.slice(end, start))) throw new Error("Drawing export: invalid path");
    if (match) end = start + match[0].length;
    return match?.[0];
  };
  const point = (): DrawingPoint => [drawingNumber(token()), drawingNumber(token())];
  let started = false;
  for (;;) {
    const command = token();
    if (command === undefined) return;
    if (command === "M") {
      started = true;
      yield { command, to: point() };
    } else if (command === "L" && started) yield { command, to: point() };
    else if (command === "Q" && started) yield { command, control: point(), to: point() };
    else if (command === "Z" && started) yield { command };
    else throw new Error(`Drawing export: unsupported path command ${command}`);
  }
}

type DrawingSheet = { readonly root: DrawingElement; readonly millimetres: readonly [number, number]; readonly view: readonly [number, number, number, number] };

/** 📐️ Read a drawing sheet in bounded steps and recover its millimetre size and view box. */
export function* scanDrawingSheet(markup: string): Generator<void, DrawingSheet> {
  const root: DrawingElement = { name: "", attributes: {}, children: [] };
  const open = [root];
  let end = 0;
  for (const match of markup.matchAll(/<(\/?)([\w:-]+)((?:\s+[\w:-]+="[^"]*")*)\s*(\/?)>/g)) {
    if (match.index !== end) throw new Error("Drawing export: invalid SVG");
    end += match[0].length;
    yield;
    if (match[1]) {
      if (match[3] || match[4] || open.length <= 1 || open.pop()!.name !== match[2]) throw new Error("Drawing export: invalid SVG");
      continue;
    }
    const attributes: Record<string, string> = {};
    for (const pair of match[3]!.matchAll(/([\w:-]+)="([^"]*)"/g)) {
      if (Object.hasOwn(attributes, pair[1]!)) throw new Error("Drawing export: duplicate attribute");
      attributes[pair[1]!] = pair[2]!;
    }
    const element: DrawingElement = { name: match[2]!, attributes, children: [] };
    open.at(-1)!.children.push(element);
    if (!match[4]) open.push(element);
  }
  if (end !== markup.length || open.length !== 1 || root.children.length !== 1 || root.children[0]!.name !== "svg") throw new Error("Drawing export: invalid SVG");
  const svg = root.children[0]!;
  const mm = (value: string | undefined) => {
    if (!value?.endsWith("mm")) throw new Error("Drawing export needs a sheet size in millimetres");
    const size = drawingNumber(value.slice(0, -2));
    if (size <= 0) throw new Error("Drawing export needs a positive sheet size");
    return size;
  };
  const values = (svg.attributes.viewBox ?? "").trim().split(/[\s,]+/).map(drawingNumber);
  if (values.length !== 4 || values[2]! <= 0 || values[3]! <= 0) throw new Error("Drawing export needs a viewBox");
  return { root: svg, millimetres: [mm(svg.attributes.width), mm(svg.attributes.height)], view: [values[0]!, values[1]!, values[2]!, values[3]!] };
}

/** 🚰️ Runs a drawing scan without handing control back to the host. */
export function completeDrawingScan<T>(scan: Generator<void, T>): T {
  for (;;) {
    const step = scan.next();
    if (step.done) return step.value;
  }
}

/** 📄️ Read a drawing sheet synchronously for a synchronous writer. */
export function drawingSheet(markup: string): DrawingSheet {
  return completeDrawingScan(scanDrawingSheet(markup));
}

export type DrawingWork = Readonly<{ signal: AbortSignal; yieldToHost: () => Promise<void> }>;

/** 🪶 Runs bounded drawing work while preserving host yields and cancellation. */
export async function runDrawingWork<T>(scan: Generator<void, T>, { signal, yieldToHost }: DrawingWork, batch: number): Promise<T> {
  try {
    for (;;) {
      signal.throwIfAborted();
      const started = performance.now();
      for (let count = 1; count <= batch; count++) {
        const step = scan.next();
        if (step.done) {
          signal.throwIfAborted();
          return step.value;
        }
        if (count % 64 === 0 && performance.now() - started >= 4) break;
      }
      signal.throwIfAborted();
      await yieldToHost();
    }
  } catch (error) {
    try { Reflect.apply(scan.return, scan, []); } catch {}
    throw error;
  }
}
