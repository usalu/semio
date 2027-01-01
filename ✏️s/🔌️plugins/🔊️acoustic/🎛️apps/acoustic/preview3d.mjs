export const pathKey = (path) => (path.order === 0 ? "direct" : path.boundaries.join(">"));

export function preview3d(scene, pair, { yaw = -0.7, pitch = 0.55, zoom = 1, source = 0, receiver = 0, paths = true, selectedPath = "", label = "3D room", sourceLabel = "Source", receiverLabel = "Listener" } = {}) {
  const room = scene.room,
    scale = (210 * zoom) / Math.max(room.width, room.depth, room.height);
  const project = (p) => {
    const x = p.x - room.width / 2,
      y = p.y - room.depth / 2,
      z = p.z - room.height / 2,
      a = x * Math.cos(yaw) - y * Math.sin(yaw),
      b = x * Math.sin(yaw) + y * Math.cos(yaw);
    return [300 + a * scale, 185 + (b * Math.sin(pitch) - z * Math.cos(pitch)) * scale];
  };
  const line = (points, color, width = 1, dash = "", inspected = false) =>
    '<polyline points="' +
    points.map((p) => project(p).join(",")).join(" ") +
    '" fill="none" stroke="' +
    color +
    '" stroke-width="' +
    width +
    '" ' +
    (dash ? 'stroke-dasharray="' + dash + '"' : "") +
    (inspected ? ' data-inspected-path="true"' : "") +
    "/>";
  const v = (x, y, z) => ({ x: x * room.width, y: y * room.depth, z: z * room.height });
  const corners = [v(0, 0, 0), v(1, 0, 0), v(1, 1, 0), v(0, 1, 0), v(0, 0, 1), v(1, 0, 1), v(1, 1, 1), v(0, 1, 1)];
  const floor = [0, 1, 2, 3].map((i) => project(corners[i]).join(",")).join(" ");
  let out = '<svg viewBox="0 0 600 370" tabindex="0" role="group" aria-label="' + label + '" data-orbit="view"><polygon points="' + floor + '" fill="#e1eadc"/>';
  for (const [a, b] of [
    [0, 1],
    [1, 2],
    [2, 3],
    [3, 0],
    [4, 5],
    [5, 6],
    [6, 7],
    [7, 4],
    [0, 4],
    [1, 5],
    [2, 6],
    [3, 7],
  ])
    out += line([corners[a], corners[b]], "#718d78", 1.5);
  const s = scene.sources[source]?.position,
    r = scene.receivers[receiver]?.position;
  if (s && r) {
    for (const path of pair?.reflections ?? []) {
      const inspected = selectedPath === pathKey(path);
      if (paths || inspected) out += line([s, ...path.points, r], inspected ? "#933e1c" : "#a96338", inspected ? 4 : 1.5, inspected ? "" : "5 5", inspected);
    }
    const inspected = selectedPath === "direct";
    out += line([s, r], "#285e4c", inspected ? 4 : 2, "", inspected);
  }
  for (const [index, item] of scene.sources.entries()) {
    if (item.directivity !== "cardioid") continue;
    const angle = item.heading * Math.PI / 180, length = Math.max(room.width, room.depth) * 0.12, origin = item.position;
    const point = (offset, distance) => ({ x: origin.x + distance * Math.sin(angle + offset), y: origin.y + distance * Math.cos(angle + offset), z: origin.z });
    out += '<g data-source-cone="' + index + '">' + line([point(-Math.PI / 6, length), origin, point(Math.PI / 6, length)], "#8a3c1b", 2) + line([origin, point(0, length * 1.2)], "#8a3c1b", 2) + '</g>';
  }
  for (const [items, selected, color, type, name] of [
    [scene.sources, source, "#a94e27", "source", sourceLabel],
    [scene.receivers, receiver, "#255d49", "receiver", receiverLabel],
  ])
    for (const [i, item] of items.entries()) {
      const [x, y] = project(item.position);
      out +=
        '<g role="button" tabindex="0" aria-label="' + name + ' ' + (i + 1) + '" aria-pressed="' + (i === selected) + '" data-preview-point="' + type + ':' + i + '"><circle cx="' + x + '" cy="' + y + '" r="20" fill="transparent"/><circle cx="' + x + '" cy="' + y + '" r="' + (i === selected ? 8 : 5) + '" fill="' + color + '" stroke="white" stroke-width="2"/><text x="' + (x + 10) + '" y="' + (y - 8) + '" font-size="11" fill="#263e30">' + (i + 1) + "</text></g>";
    }
  if (r) {
    const length = Math.max(room.width, room.depth) * 0.1,
      angle = (scene.receivers[receiver].heading * Math.PI) / 180;
    out += line([r, { x: r.x + length * Math.sin(angle), y: r.y + length * Math.cos(angle), z: r.z }], "#173e30", 3);
  }
  return out + "</svg>";
}
