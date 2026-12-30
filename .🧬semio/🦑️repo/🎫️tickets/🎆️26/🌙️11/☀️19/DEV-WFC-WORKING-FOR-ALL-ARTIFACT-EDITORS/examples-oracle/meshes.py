"""Tile meshes in the unit cube, built from convex solids whose triangles wind counter-clockwise seen from outside."""


def solid(points, faces):
    return (points, faces)


def box(x0, y0, z0, x1, y1, z1):
    p = [(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0), (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)]
    return solid(p, [(0, 1, 2, 3), (4, 5, 6, 7), (0, 1, 5, 4), (3, 2, 6, 7), (0, 3, 7, 4), (1, 2, 6, 5)])


def pyramid(x0, y0, z0, x1, y1, z1):
    """Apex above the middle of the base at height y1."""
    p = [(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1), ((x0 + x1) / 2, y1, (z0 + z1) / 2)]
    return solid(p, [(0, 1, 2, 3), (0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)])


def gable(x0, y0, z0, x1, y1, z1, along="x"):
    """A pitched roof whose ridge runs along the given horizontal axis."""
    if along == "x":
        p = [(x0, y0, z0), (x0, y0, z1), (x0, y1, (z0 + z1) / 2), (x1, y0, z0), (x1, y0, z1), (x1, y1, (z0 + z1) / 2)]
    else:
        p = [(x0, y0, z0), (x1, y0, z0), ((x0 + x1) / 2, y1, z0), (x0, y0, z1), (x1, y0, z1), ((x0 + x1) / 2, y1, z1)]
    return solid(p, [(0, 1, 2), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)])


def triangles(solids):
    """Flattens solids into the document's positions and indices, turning every face outward."""
    positions, indices = [], []
    for points, faces in solids:
        base = len(positions) // 3
        for p in points:
            positions += [round(float(c), 4) + 0.0 for c in p]
        centre = [sum(p[i] for p in points) / len(points) for i in range(3)]
        for face in faces:
            for k in range(1, len(face) - 1):
                tri = [face[0], face[k], face[k + 1]]
                a, b, c = (points[i] for i in tri)
                u = [b[i] - a[i] for i in range(3)]
                v = [c[i] - a[i] for i in range(3)]
                n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
                if sum(n[i] * (a[i] - centre[i]) for i in range(3)) < 0:
                    tri = [tri[0], tri[2], tri[1]]
                indices += [base + i for i in tri]
    return positions, indices


NOTHING = ([0.0] * 9, [0, 1, 2])
