type DrawnRectangle = { readonly width: number; readonly height: number; readonly page: readonly number[] };

/** 🧭️ Checks the downloaded rectangle with the browser's SVG parser and path geometry. */
export function inspectSvgDownload({ contents, expected }: { contents: string; expected: DrawnRectangle }) {
  const dom = new DOMParser().parseFromString(contents, "image/svg+xml");
  const root = dom.documentElement;
  const svgNamespace = "http://www.w3.org/2000/svg";
  const paths = root.getElementsByTagNameNS(svgNamespace, "path");
  if (root.namespaceURI !== svgNamespace || root.localName !== "svg" || paths.length !== 1)
    throw new Error("Expected one path in a valid SVG document");
  const dimensions = ["width", "height"].map(name => Number(root.getAttribute(name)));
  if (dimensions.some((size, index) => size !== expected.page[index])) throw new Error("SVG page dimensions differ from the committed drawing");
  const path = paths[0] as SVGPathElement;
  const d = path.getAttribute("d") ?? "";
  if (!/[zZ]\s*$/.test(d)) throw new Error("The SVG rectangle path is open");
  const distances = [0, expected.width, expected.width + expected.height, 2 * expected.width + expected.height, 2 * (expected.width + expected.height)];
  const expectedPoints = [[0, 0], [expected.width, 0], [expected.width, expected.height], [0, expected.height], [0, 0]];
  const points = distances.map(distance => path.getPointAtLength(distance)).map(({ x, y }) => [x, y]);
  if (Math.abs(path.getTotalLength() - distances[4]) > 1e-4 ||
      points.some((point, index) => point.some((coordinate, axis) => Math.abs(coordinate - expectedPoints[index][axis]) > 1e-4)))
    throw new Error("SVG path differs from the committed rectangle");
  return { dimensions, points };
}
