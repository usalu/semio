/** 🧾️ Reads visible geometry from the SVG published by the mounted Layout. */
export function drawingSvgGeometry(source) {
  const document = new DOMParser().parseFromString(source, "image/svg+xml");
  const root = document.documentElement;
  if (root.localName !== "svg" || root.namespaceURI !== "http://www.w3.org/2000/svg" || document.querySelector("parsererror")) {
    throw new Error("Layout export did not contain valid SVG");
  }
  const attributes = ["d", "x", "y", "x1", "y1", "x2", "y2", "width", "height", "cx", "cy", "r", "rx", "ry", "points"];
  return [...root.querySelectorAll("path, rect, ellipse, circle, line, polyline, polygon")]
    .filter(node => !node.closest("defs, clipPath, mask, pattern, marker, symbol"))
    .map(node => {
      const transforms = [];
      for (let group = node; group; group = group.parentElement) {
        const transform = group.getAttribute("transform");
        if (transform) transforms.unshift(transform);
      }
      const geometry = attributes.flatMap(name => node.hasAttribute(name) ? [[name, node.getAttribute(name)]] : []);
      return JSON.stringify([node.localName, transforms, geometry]);
    })
    .sort();
}
