"""Painter's-algorithm isometric view of solved 3D examples."""

import render


def view(path, faces, scale=28):
    """faces: list of (corner points in world space with y up, rgb)."""
    project = lambda p: ((p[0] - p[2]) * 0.866, (p[0] + p[2]) * 0.5 - p[1])
    drawn = []
    for corners, color in faces:
        a, b, c = corners[:3]
        u = [b[i] - a[i] for i in range(3)]
        v = [c[i] - a[i] for i in range(3)]
        n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        length = sum(x * x for x in n) ** 0.5
        if length == 0 or n[0] + n[1] * 1.0 + n[2] <= 0:
            continue
        shade = 0.55 + 0.45 * max(0, (0.3 * n[0] + 0.85 * n[1] + 0.55 * n[2]) / length / 1.05)
        depth = sum(p[0] + p[2] + p[1] * 1.0 for p in corners) / len(corners)
        drawn.append((depth, [project(p) for p in corners], tuple(int(min(255, x * shade)) for x in color[:3])))
    drawn.sort(key=lambda d: d[0])
    xs = [q[0] for d in drawn for q in d[1]]
    ys = [q[1] for d in drawn for q in d[1]]
    canvas = render.Canvas(int((max(xs) - min(xs)) * scale) + 20, int((max(ys) - min(ys)) * scale) + 20, (236, 240, 244))
    for _, points, color in drawn:
        canvas.polygon([((x - min(xs)) * scale + 10, (y - min(ys)) * scale + 10) for x, y in points], color)
    canvas.save(path)
