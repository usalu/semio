"""🧿️ Oracle of the exposed area with outward normals: trimesh builds the cubes, the cylinder and the open loft skin itself and decides which triangles of a target are exposed, those whose probe, moved `eps` out along trimesh's own face normal, lies inside no other mesh (ray parity `contains`).

The tube is cut at half its length so that every triangle lies in one half, as the box of the last case does; closedness is trimesh's watertightness.

@see https://trimesh.org/trimesh.base.html#trimesh.base.Trimesh.contains
@see ./🥒️.feature
"""
import numpy as np
import trimesh

from semio_repo_test import Adapter, Outcome

EPS = 1e-3
SECTIONS = 64


def cube(centre):
    return trimesh.creation.box(extents=[1, 1, 1], transform=trimesh.transformations.translation_matrix(centre))


def ring(z):
    angles = np.arange(SECTIONS) * 2 * np.pi / SECTIONS
    return np.column_stack([0.1 * np.cos(angles), 0.1 * np.sin(angles), np.full(SECTIONS, z)])


def skin(zs):
    vertices = np.vstack([ring(z) for z in zs])
    faces = []
    for k in range(len(zs) - 1):
        for i in range(SECTIONS):
            a, b = k * SECTIONS + i, k * SECTIONS + (i + 1) % SECTIONS
            c, d = a + SECTIONS, b + SECTIONS
            faces += [[a, b, d], [a, d, c]]
    return trimesh.Trimesh(vertices=vertices, faces=faces, process=False)


def tube():
    return skin([0.0, 0.5, 1.0])


def capped_tube():
    base = tube()
    n = len(base.vertices)
    vertices = np.vstack([base.vertices, [[0, 0, 0], [0, 0, 1]]])
    faces = base.faces.tolist()
    for i in range(SECTIONS):
        j = (i + 1) % SECTIONS
        faces.append([n, j, i])
        faces.append([n + 1, 2 * SECTIONS + i, 2 * SECTIONS + j])
    return trimesh.Trimesh(vertices=vertices, faces=faces, process=True)


def cylinder():
    return trimesh.creation.cylinder(radius=0.1, height=1.0, sections=SECTIONS, transform=trimesh.transformations.translation_matrix([0, 0, 0.5]))


def mirrored(mesh):
    flip = np.diag([-1.0, 1.0, 1.0, 1.0])
    out = mesh.copy()
    out.apply_transform(flip)
    return out


def exposed(target, others):
    probes = target.triangles_center + target.face_normals * EPS
    buried = np.zeros(len(probes), dtype=bool)
    for other in others:
        buried |= other.contains(probes)
    return float(target.area_faces[~buried].sum())


def rounded(value):
    return round(value * 100) / 100


def area_case(target, others):
    return lambda ctx: Outcome({"exposedAreaM2": rounded(exposed(target(), others()))})


def closedness(ctx):
    return Outcome({"cylinder": bool(cylinder().is_watertight), "openSkin": bool(tube().is_watertight), "cappedTube": bool(capped_tube().is_watertight)})


def adapter() -> Adapter:
    box = trimesh.creation.box(extents=[1, 1, 0.5], transform=trimesh.transformations.translation_matrix([0, 0, 0.25]))
    return (
        Adapter("python")
        .oracle("inside-out-cube", area_case(lambda: cube([0.5, 0.5, 0.5]), lambda: [cube([1, 0.5, 0.5])]))
        .oracle("touching-cubes", area_case(lambda: cube([0.5, 0.5, 0.5]), lambda: [cube([1.5, 0.5, 0.5])]))
        .oracle("loft-on-cylinder", area_case(tube, lambda: [cylinder()]))
        .oracle("left-handed-loft", area_case(lambda: mirrored(tube()), lambda: [mirrored(cylinder())]))
        .oracle("loft-in-box", area_case(tube, lambda: [box]))
        .oracle("closedness", closedness)
    )
