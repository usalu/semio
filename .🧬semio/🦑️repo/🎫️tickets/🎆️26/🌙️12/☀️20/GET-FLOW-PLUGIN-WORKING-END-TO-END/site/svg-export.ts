/** 🖼️ Independently checks the geometry of the downloaded default ellipse. */
import type { Page } from "playwright";
import fixture from "./svg-export.json" with { type: "json" };

/** 📐️ Measures a single untransformed SVG path without executing downloaded markup. */
export async function inspectEllipseSvgV1(page: Page, xml: string): Promise<{ bounds: number[]; length: number; maxDeviation: number; darkPixels: number }> {
  return page.evaluate(async ({ xml, ellipse, stroke, tolerance }) => {
    const doc = new DOMParser().parseFromString(xml, "image/svg+xml");
    if (doc.doctype || doc.querySelector("parsererror") || doc.documentElement.localName !== "svg" || doc.documentElement.namespaceURI !== "http://www.w3.org/2000/svg") throw new Error("Download is not valid SVG XML");
    const root = doc.documentElement;
    if ([...root.children].some(child => !["path", "title"].includes(child.localName) || child.children.length !== 0 || child.namespaceURI !== root.namespaceURI) || [...root.attributes].some(attr => !["xmlns", "width", "height", "viewBox"].includes(attr.name))) throw new Error("Unexpected SVG content or root attributes");
    const elements = [...doc.querySelectorAll("path,ellipse,circle,rect,line,polyline,polygon,text,use")];
    if (elements.length !== 1 || elements[0]!.localName !== "path" || elements[0]!.hasAttribute("transform") || elements[0]!.parentElement !== doc.documentElement) throw new Error("Expected one untransformed ellipse path");
    const d = elements[0]!.getAttribute("d");
    if (!d || !/[zZ]\s*$/.test(d)) throw new Error("Ellipse path is not closed");
    if ([...elements[0]!.attributes].some(attr => !["d", "fill", "stroke", "stroke-width", "stroke-linecap", "stroke-linejoin", "stroke-miterlimit"].includes(attr.name))) throw new Error("Unexpected SVG path attributes");
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.style.cssText = "position:fixed;left:-10000px;top:-10000px;opacity:0;pointer-events:none";
    const path = document.createElementNS(svg.namespaceURI, "path"); path.setAttribute("d", d); svg.append(path); document.body.append(svg);
    try {
      const box = path.getBBox(), length = path.getTotalLength(), bounds = [box.x, box.y, box.width, box.height];
      const expected = [ellipse.cx - ellipse.rx, ellipse.cy - ellipse.ry, ellipse.rx * 2, ellipse.ry * 2];
      if (bounds.some((n, i) => !Number.isFinite(n) || Math.abs(n - expected[i]!) > tolerance * Math.max(1, Math.abs(expected[i]!)))) throw new Error("SVG ellipse bounds differ from fixture");
      if (!Number.isFinite(length) || length <= 0) throw new Error("SVG path has no measurable length");
      let maxDeviation = 0;
      for (let i = 0; i < 128; i++) {
        const point = path.getPointAtLength(length * i / 128);
        const radiusSquared = ((point.x - ellipse.cx) / ellipse.rx) ** 2 + ((point.y - ellipse.cy) / ellipse.ry) ** 2;
        maxDeviation = Math.max(maxDeviation, Math.abs(radiusSquared - 1));
      }
      if (maxDeviation > tolerance) throw new Error("SVG path does not trace the expected ellipse");
      const h = ((ellipse.rx - ellipse.ry) / (ellipse.rx + ellipse.ry)) ** 2;
      const perimeter = Math.PI * (ellipse.rx + ellipse.ry) * (1 + 3 * h / (10 + Math.sqrt(4 - 3 * h)));
      if (Math.abs(length - perimeter) > perimeter * tolerance) throw new Error("SVG ellipse path length differs from fixture");
      const source = elements[0]!;
      for (const attr of ["fill", "stroke", "stroke-width"]) if (source.hasAttribute(attr)) path.setAttribute(attr, source.getAttribute(attr)!);
      const style = getComputedStyle(path);
      if (style.stroke !== stroke.css || Math.abs(parseFloat(style.strokeWidth) - stroke.width) > tolerance || style.strokeOpacity !== "1") throw new Error("Expected the fixture's opaque black one-unit stroke");
      const url = URL.createObjectURL(new Blob([xml], { type: "image/svg+xml" }));
      let darkPixels = 0;
      try {
        const image = new Image(); image.src = url; await image.decode();
        const canvas = document.createElement("canvas"); canvas.width = 400; canvas.height = 200;
        const context = canvas.getContext("2d")!; context.drawImage(image, 0, 0, canvas.width, canvas.height);
        const pixels = context.getImageData(0, 0, canvas.width, canvas.height).data;
        for (let i = 0; i < pixels.length; i += 4) if (pixels[i]! < 32 && pixels[i + 1]! < 32 && pixels[i + 2]! < 32 && pixels[i + 3]! > 128) darkPixels++;
      } finally { URL.revokeObjectURL(url); }
      if (darkPixels < 20) throw new Error("Downloaded SVG does not render the expected dark ink");
      return { bounds, length, maxDeviation, darkPixels };
    } finally { svg.remove(); }
  }, { xml, ellipse: fixture.ellipse, stroke: fixture.stroke, tolerance: fixture.tolerance });
}
