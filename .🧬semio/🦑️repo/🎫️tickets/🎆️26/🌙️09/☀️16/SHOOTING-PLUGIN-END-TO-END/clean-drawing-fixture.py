"""🧫️ Writes the clean drawing fixture; expected values come from this independent ray caster and z-buffer."""
from pathlib import Path
import json
import math

TICKET = Path(__file__).resolve().parent
ROOT = next(parent for parent in TICKET.parents if (parent / 'AGENTS.md').is_file())
FIXTURE = ROOT / '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/🖋️clean-drawing/🔣️.json'
SUPERSAMPLE = 6
STEP = 0.05
OUTLINE_MINIMUM = 2.0

def add(a, b): return [a[i] + b[i] for i in range(3)]
def sub(a, b): return [a[i] - b[i] for i in range(3)]
def mul(a, s): return [v * s for v in a]
def dot(a, b): return sum(a[i] * b[i] for i in range(3))
def cross(a, b): return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
def norm(a): return math.sqrt(dot(a, a))
def unit(a): return mul(a, 1 / norm(a))
def linear(c): return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
def encode(c):
    c = min(max(c, 0), 1)
    return round((c * 12.92 if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055) * 255)
def rgb(color): return [linear(int(color[i:i + 2], 16) / 255) for i in (1, 3, 5)]
def css(values): return 'rgb(%d,%d,%d)' % tuple(encode(v) for v in values)

def box(low, high, color, layer=''):
    x, y, z = zip(low, high)
    positions = [[x[i & 1], y[i >> 1 & 1], z[i >> 2 & 1]] for i in range(8)]
    quads = [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)]
    return primitive(positions, [i for a, b, c, d in quads for i in (a, b, c, a, c, d)], color, layer)

def quad(x, y, z, color, layer='', opacity=1, double=False):
    positions = [[x[0], y[0], z], [x[1], y[0], z], [x[1], y[1], z], [x[0], y[1], z]]
    return primitive(positions, [0, 1, 2, 0, 2, 3], color, layer, opacity, double)

def primitive(positions, indices, color, layer='', opacity=1, double=False):
    return {'layer': layer, 'color': color, 'opacity': opacity, 'doubleSided': double, 'positions': positions, 'indices': indices}

def cylinder(segments, radius, half, color):
    ring = [[radius * math.cos(2 * math.pi * i / segments), radius * math.sin(2 * math.pi * i / segments)] for i in range(segments)]
    ring = [[round(x, 9), round(y, 9)] for x, y in ring]
    positions = [[x, y, -half] for x, y in ring] + [[x, y, half] for x, y in ring] + [[0, 0, -half], [0, 0, half]]
    indices = []
    for i in range(segments):
        j = (i + 1) % segments
        indices += [i, j, segments + j, i, segments + j, segments + i, 2 * segments, j, i, 2 * segments + 1, segments + i, segments + j]
    return primitive(positions, indices, color)

def sphere(segments, rings, radius):
    positions = [[0, 0, radius]]
    for k in range(1, rings):
        theta = math.pi * k / rings
        for j in range(segments):
            phi = 2 * math.pi * j / segments
            positions.append([radius * math.sin(theta) * math.cos(phi), radius * math.sin(theta) * math.sin(phi), radius * math.cos(theta)])
    positions.append([0, 0, -radius])
    at = lambda k, j: 1 + (k - 1) * segments + j % segments
    indices = []
    for j in range(segments):
        indices += [0, at(1, j), at(1, j + 1)]
        for k in range(1, rings - 1):
            indices += [at(k, j), at(k + 1, j), at(k + 1, j + 1), at(k, j), at(k + 1, j + 1), at(k, j + 1)]
        indices += [at(rings - 1, j), len(positions) - 1, at(rings - 1, j + 1)]
    return primitive(positions, indices, '#808080')

class Camera:
    def __init__(self, request):
        camera = request['camera']
        self.eye, self.target = camera['position'], camera['target']
        self.z = unit(sub(self.eye, self.target))
        self.x = unit(cross(camera['up'], self.z))
        self.y = cross(self.z, self.x)
        self.ortho = camera['projection'] == 'orthographic'
        self.size = (request['width'], request['height'])
        self.zoom = camera.get('zoom', 1)
        self.f = None if self.ortho else self.zoom / math.tan(math.radians(camera['fov']) / 2)

    def project(self, p):
        v = sub(p, self.eye)
        x, y, z = dot(v, self.x), dot(v, self.y), -dot(v, self.z)
        if self.ortho:
            return [x * self.zoom, -y * self.zoom, z]
        h = self.size[1] / 2
        return [x / z * self.f * h, -y / z * self.f * h, -1 / z]

    def toward(self, p):
        return self.z if self.ortho else sub(self.eye, p)

def triangles(mesh, hidden=()):
    for part in mesh['primitives']:
        if part['layer'] in hidden:
            continue
        for i in range(0, len(part['indices']), 3):
            yield part, [part['positions'][part['indices'][i + k]] for k in range(3)]

def normal(points): return unit(cross(sub(points[1], points[0]), sub(points[2], points[0])))

def front(camera, points): return dot(normal(points), camera.toward(points[0])) > 1e-9

def occluded(camera, faces, p):
    direction = camera.toward(p)
    for points in faces:
        a, b, c = points
        e1, e2 = sub(b, a), sub(c, a)
        h = cross(direction, e2)
        det = dot(e1, h)
        if abs(det) < 1e-12:
            continue
        s = sub(p, a)
        u = dot(s, h) / det
        q = cross(s, e1)
        v = dot(direction, q) / det
        t = dot(e2, q) / det
        if u > 1e-9 and v > 1e-9 and u + v < 1 - 1e-9 and t > 1e-6 and (camera.ortho or t < 1):
            return True
    return False

def covered(camera, projected, x, y):
    for a, b, c in projected:
        d = [(q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0]) for p, q in ((a, b), (b, c), (c, a))]
        if all(v >= -1e-9 for v in d) or all(v <= 1e-9 for v in d):
            return True
    return False

def mesh_edges(camera, mesh, crease, hidden=()):
    edges = {}
    for part, points in triangles(mesh, hidden):
        for k in range(3):
            a, b = points[k], points[(k + 1) % 3]
            key = tuple(sorted((tuple(a), tuple(b))))
            edges.setdefault(key, []).append((normal(points), front(camera, points)))
    result = []
    for key, faces in edges.items():
        boundary = len(faces) != 2
        sharp = not boundary and math.degrees(math.acos(max(-1, min(1, dot(faces[0][0], faces[1][0]))))) > crease
        silhouette = not boundary and faces[0][1] != faces[1][1]
        if boundary or sharp or silhouette:
            result.append([list(key[0]), list(key[1])])
    return result

def classify(camera, mesh, segments, outline):
    faces = [p for part, p in triangles(mesh) if part['opacity'] >= 1 and (part['doubleSided'] or front(camera, p))]
    every = [[camera.project(q) for q in p] for part, p in triangles(mesh) if part['opacity'] >= 1 and (part['doubleSided'] or front(camera, p))]
    lengths = {'outline': 0.0, 'visible': 0.0, 'hidden': 0.0}
    for a, b in segments:
        pa, pb = camera.project(a), camera.project(b)
        length = math.hypot(pb[0] - pa[0], pb[1] - pa[1])
        count = max(1, math.ceil(length / STEP))
        nx, ny = -(pb[1] - pa[1]) / length, (pb[0] - pa[0]) / length
        runs = []
        for i in range(count):
            p = add(a, mul(sub(b, a), (i + 0.5) / count))
            q = camera.project(p)
            name = 'hidden'
            if not occluded(camera, faces, p):
                name = 'visible'
                if outline and any(not covered(camera, every, q[0] + s * 0.25 * nx, q[1] + s * 0.25 * ny) for s in (1, -1)):
                    name = 'outline'
            start, end = camera.project(add(a, mul(sub(b, a), i / count))), camera.project(add(a, mul(sub(b, a), (i + 1) / count)))
            part = math.hypot(end[0] - start[0], end[1] - start[1])
            if runs and runs[-1][0] == name:
                runs[-1][1] += part
            else:
                runs.append([name, part])
        for name, part in runs:
            lengths['visible' if name == 'outline' and len(runs) > 1 and part < OUTLINE_MINIMUM else name] += part
    return lengths

def paint(camera, request, part, points):
    drawing = request.get('drawing', {})
    style = drawing.get('fillStyle', 'shaded')
    albedo = rgb(part['color'])
    if style == 'flat':
        return css(albedo)
    lights = request['lights']
    az, el = math.radians(lights['sunAzimuth']), math.radians(lights['sunElevation'])
    light = [math.cos(el) * math.cos(az), math.cos(el) * math.sin(az), math.sin(el)]
    n = normal(points)
    if not front(camera, points):
        n = mul(n, -1)
    amount = max(dot(n, light), 0)
    if style == 'tones':
        steps = drawing.get('fillTones', 3) - 1
        amount = math.floor(amount * steps + 0.5) / steps
    ambient, sun = rgb(lights['ambientColor']), rgb(lights['sunColor'])
    return css([(ambient[i] * lights['ambientIntensity'] + sun[i] * lights['sunIntensity'] * amount) * albedo[i] for i in range(3)])

def fills(camera, request, mesh):
    width, height = request['width'], request['height']
    columns, rows = width * SUPERSAMPLE, height * SUPERSAMPLE
    depth, label = {}, {}
    for part, points in triangles(mesh):
        if not (part['doubleSided'] or front(camera, points)) or part['opacity'] < 1:
            continue
        name = (paint(camera, request, part, points), 1)
        a, b, c = [camera.project(p) for p in points]
        area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if abs(area) < 1e-9:
            continue
        xs, ys = [a[0], b[0], c[0]], [a[1], b[1], c[1]]
        for row in range(max(0, int((min(ys) + height / 2) * SUPERSAMPLE)), min(rows, int((max(ys) + height / 2) * SUPERSAMPLE) + 1)):
            y = (row + 0.5) / SUPERSAMPLE - height / 2
            for column in range(max(0, int((min(xs) + width / 2) * SUPERSAMPLE)), min(columns, int((max(xs) + width / 2) * SUPERSAMPLE) + 1)):
                x = (column + 0.5) / SUPERSAMPLE - width / 2
                w0 = ((b[0] - x) * (c[1] - y) - (b[1] - y) * (c[0] - x)) / area
                w1 = ((c[0] - x) * (a[1] - y) - (c[1] - y) * (a[0] - x)) / area
                w2 = 1 - w0 - w1
                if w0 >= 0 and w1 >= 0 and w2 >= 0:
                    d = w0 * a[2] + w1 * b[2] + w2 * c[2]
                    at = row * columns + column
                    if at not in depth or d < depth[at] - 1e-6:
                        depth[at], label[at] = d, name
    totals = {}
    for name in label.values():
        totals[name] = totals.get(name, 0) + 1 / SUPERSAMPLE ** 2
    return [{'layer': '', 'color': color, 'opacity': opacity, 'area': round(area, 1)} for (color, opacity), area in sorted(totals.items(), key=lambda item: item[1])]

LIGHTS = {'ambientColor': '#ffffff', 'ambientIntensity': 0.3, 'sunColor': '#ffffff', 'sunAzimuth': -60, 'sunElevation': 40, 'sunIntensity': 0.8}

def request(position, drawing, projection='orthographic', zoom=60, fov=None, up=(0, 0, 1), **extra):
    camera = {'projection': projection, 'position': list(position), 'target': [0, 0, 0], 'up': list(up), 'zoom': zoom}
    if fov:
        camera['fov'] = fov
    return {'width': 240, 'height': 200, 'camera': camera, 'lights': LIGHTS, 'drawing': {'background': False, **drawing}, **extra}

def line(layer, length, polylines=None, closed=None, stroke='rgb(0,0,0)', width=1, dashed=False):
    result = {'layer': layer, 'length': round(length, 2), 'stroke': stroke, 'width': width, 'dashed': dashed}
    if polylines is not None:
        result['polylines'] = polylines
    if closed is not None:
        result['closed'] = closed
    return result

def solid(req, mesh, segments, counts, crease=30, extra_segments=()):
    camera = Camera(req)
    drawing = req['drawing']
    outline = drawing.get('outlineLines', False)
    lengths = classify(camera, mesh, segments if segments is not None else mesh_edges(camera, mesh, crease) + list(extra_segments), outline)
    lines, groups = {}, ['fills'] if drawing.get('fill', True) else []
    for name, enabled, stroke, width in [('hidden', drawing.get('hiddenLines', False), 'rgb(128,128,128)', 1), ('visible', drawing.get('visibleLines', True), 'rgb(0,0,0)', 1), ('outline', outline, 'rgb(0,0,0)', 2)]:
        if enabled and lengths[name] > 0.5:
            polylines, closed = counts.get(name, (None, None))
            lines[name] = [line('', lengths[name], polylines, closed, stroke, width, name == 'hidden')]
            groups.append(name + '-lines')
    expected = {'groups': groups, 'lines': lines}
    if drawing.get('fill', True):
        expected['fills'] = fills(camera, req, mesh)
    return expected

def rect_area(w, h, zoom): return round(w * h * zoom * zoom, 1)
def shaded_top(color, lights=LIGHTS):
    albedo = rgb(color)
    amount = math.sin(math.radians(lights['sunElevation']))
    return css([(lights['ambientIntensity'] + lights['sunIntensity'] * amount) * albedo[i] for i in range(3)])

def build():
    meshes, cases = {}, []
    meshes['box'] = {'primitives': [box([-1, -0.8, -0.6], [1, 0.8, 0.6], '#c08040')], 'edges': []}
    req = request((4, -5, 3), {'hiddenLines': True, 'outlineLines': True}, 'perspective', 1, 35)
    cases.append({'name': 'box-perspective', 'mesh': 'box', 'request': req, 'expected': solid(req, meshes['box'], None, {'outline': (1, 1), 'visible': (2, 0), 'hidden': (2, 0)})})
    meshes['cylinder'] = {'primitives': [cylinder(24, 1, 1, '#6090c0')], 'edges': []}
    req = request((3.25, -5.629165125, 3.7), {'outlineLines': True, 'fillStyle': 'flat'})
    cases.append({'name': 'cylinder-crease-30', 'mesh': 'cylinder', 'request': req, 'expected': solid(req, meshes['cylinder'], None, {'outline': (1, 1), 'visible': (1, 0)})})
    meshes['intersecting-boxes'] = {'primitives': [box([-1.2, -0.8, -0.8], [0.4, 0.8, 0.8], '#c08040'), box([-0.2, -0.5, -0.3], [1.4, 0.5, 1.3], '#40a060')], 'edges': []}
    loop = [[[-0.2, -0.5, 0.8], [-0.2, 0.5, 0.8]], [[-0.2, -0.5, 0.8], [0.4, -0.5, 0.8]], [[-0.2, 0.5, 0.8], [0.4, 0.5, 0.8]], [[0.4, -0.5, 0.8], [0.4, -0.5, -0.3]], [[0.4, 0.5, 0.8], [0.4, 0.5, -0.3]], [[0.4, -0.5, -0.3], [0.4, 0.5, -0.3]]]
    for name, enabled in [('intersecting-boxes', True), ('intersecting-boxes-without-intersection-lines', False)]:
        req = request((4.3, -5.1, 3.4), {'hiddenLines': True, 'intersectionLines': enabled, 'fillStyle': 'flat'})
        cases.append({'name': name, 'mesh': 'intersecting-boxes', 'request': req, 'expected': solid(req, meshes['intersecting-boxes'], None, {}, extra_segments=loop if enabled else ())})
    meshes['layers'] = {'primitives': [
        box([-2, -1, 0], [-0.8, 1, 0.5], '#808080', 'Walls'),
        box([-0.4, -1, 0], [0.8, 1, 0.5], '#a06040', 'Roof'),
        box([-1.6, -0.5, 1], [-1.2, 0.5, 1.5], '#40a0a0', 'Furniture'),
        box([1.2, -0.5, 0], [2, 0.5, 0.5], '#6060c0', 'Ground'),
    ], 'edges': []}
    mappings = [
        {'source': 'Walls', 'target': 'Structure', 'color': '#cc0000', 'width': 3, 'fillColor': '#ffeeaa'},
        {'source': 'Roof', 'target': 'Structure', 'color': '#cc0000', 'width': 3, 'fillColor': '#ffeeaa'},
        {'source': 'Furniture', 'visible': False},
    ]
    top = lambda drawing: request((0, 0, 10), drawing, zoom=50, up=(0, 1, 0))
    perimeter = lambda w, h: 2 * (w + h) * 50
    req = top({'layerMappings': mappings, 'hiddenLines': True})
    cases.append({'name': 'layers-mapped', 'mesh': 'layers', 'request': req, 'expected': {
        'groups': ['fills', 'visible-lines'],
        'fills': [{'layer': 'Ground', 'color': shaded_top('#6060c0'), 'opacity': 1, 'loops': 1, 'area': rect_area(0.8, 1, 50)}, {'layer': 'Structure', 'color': 'rgb(255,238,170)', 'opacity': 1, 'loops': 2, 'area': rect_area(2.4, 2, 50)}],
        'lines': {'visible': [line('Structure', 2 * perimeter(1.2, 2), 2, 2, 'rgb(204,0,0)', 3), line('Ground', perimeter(0.8, 1), 1, 1)]},
        'layers': ['Structure', 'Ground'],
    }})
    req = top({'layerMappings': [{'source': 'Walls', 'visible': False}, {'source': 'Roof', 'visible': False}, {'source': 'Furniture', 'target': 'Kept'}], 'fill': False, 'outlineLines': True})
    cases.append({'name': 'layers-hidden', 'mesh': 'layers', 'request': req, 'expected': {
        'groups': ['outline-lines'],
        'lines': {'outline': [line('Kept', perimeter(0.4, 1), 1, 1, width=2), line('Ground', perimeter(0.8, 1), 1, 1, width=2)]},
        'layers': ['Kept', 'Ground'],
    }})
    meshes['tent'] = {'primitives': [box([-1, -0.8, -0.6], [1, 0.8, 0.6], '#c08040')], 'edges': []}
    for name, drawing in [('fill-shaded', {'fillStyle': 'shaded'}), ('fill-flat', {'fillStyle': 'flat'}), ('fill-tones', {'fillStyle': 'tones', 'fillTones': 2})]:
        req = request((4, -5, 3), {**drawing, 'visibleLines': False})
        cases.append({'name': name, 'mesh': 'box', 'request': req, 'expected': solid(req, meshes['box'], None, {})})
    meshes['glass'] = {'primitives': [quad((-1.5, 0.5), (-1, 1), 0, '#2040c0'), quad((-0.5, 1.5), (-0.5, 0.5), 1, '#c04020', opacity=0.5)], 'edges': []}
    req = top({'fillStyle': 'flat', 'visibleLines': False})
    cases.append({'name': 'transparent-over-opaque', 'mesh': 'glass', 'request': req, 'expected': {
        'groups': ['fills'],
        'fills': [{'layer': '', 'color': 'rgb(32,64,192)', 'opacity': 1, 'loops': 1, 'area': rect_area(2, 2, 50)}, {'layer': '', 'color': 'rgb(192,64,32)', 'opacity': 0.5, 'loops': 1, 'area': rect_area(2, 1, 50)}],
        'fillOrder': ['rgb(32,64,192)', 'rgb(192,64,32)'],
    }})
    req = request((4, -5, 3), {'background': True, 'fillStyle': 'flat'}, zoom=110, shape='ellipse', background='#102030')
    camera = Camera(req)
    cases.append({'name': 'ellipse-mask', 'mesh': 'box', 'request': req, 'expected': {'groups': ['background', 'fills', 'visible-lines'], 'clip': True}})
    meshes['sphere'] = {'generator': 'uvSphere', 'segments': 50, 'rings': 51, 'radius': 1.5, 'color': '#808080'}
    req = request((4, -5, 3), {'outlineLines': True, 'fillStyle': 'flat', 'hiddenLines': True}, zoom=60)
    cases.append({'name': 'sphere-5k', 'mesh': 'sphere', 'request': req, 'expected': {
        'groups': ['fills', 'outline-lines'],
        'fills': [{'layer': '', 'color': 'rgb(128,128,128)', 'opacity': 1, 'loops': 1, 'area': round(math.pi * 90 ** 2, 1)}],
        'lines': {'outline': [line('', 2 * math.pi * 90, 1, 1, width=2)]},
    }})
    colors = ['#c08040', '#40a060', '#6090c0', '#b04060', '#8070b0', '#909030']
    pins = []
    for j in range(8):
        for i in range(8):
            x, y = round(-1.15 + 0.3 * i + 0.05 * (j % 3), 3), round(-1.15 + 0.3 * j, 3)
            pins.append(box([x, y, 0], [round(x + 0.2, 3), round(y + 0.2, 3), round(0.4 + 0.2 * ((i * 5 + j * 3) % 7), 3)], colors[(i + 2 * j) % len(colors)]))
    meshes['pins'] = {'primitives': pins, 'edges': []}
    pane = primitive([[-1.3, 0, 0], [1.3, 0, 0], [1.3, 0, 1.3], [-1.3, 0, 1.3]], [0, 1, 2, 0, 2, 3], '#e0e0ff', opacity=0.5, double=True)
    meshes['pins-glass'] = {'primitives': pins + [pane], 'edges': []}
    req = request((4, -5, 2.5), {'fillStyle': 'flat', 'outlineLines': True}, zoom=75)
    cases.append({'name': 'dense-occlusion', 'mesh': 'pins', 'request': req, 'expected': {'groups': ['fills', 'visible-lines', 'outline-lines'], 'fills': fills(Camera(req), req, meshes['pins'])}})
    cases.append({'name': 'dense-occlusion-glass', 'mesh': 'pins-glass', 'request': req, 'expected': {'groups': ['fills', 'visible-lines', 'outline-lines']}})
    lifted = lambda x, y: [x, y, round(0.35 * x + 0.25 * y, 6)]
    sheet = lambda x, y, color, order: primitive([lifted(x[0], y[0]), lifted(x[1], y[0]), lifted(x[1], y[1]), lifted(x[0], y[1])], order, color)
    meshes['coplanar'] = {'primitives': [sheet((-1.3, 0.4), (-1.1, 0.3), '#c08040', [0, 1, 2, 0, 2, 3]), sheet((-0.5, 1.2), (-0.4, 1.1), '#6090c0', [0, 1, 3, 1, 2, 3])], 'edges': []}
    req = request((1, -2, 6), {'fillStyle': 'flat', 'visibleLines': False}, zoom=70)
    cases.append({'name': 'coplanar-overlap', 'mesh': 'coplanar', 'request': req, 'expected': {'groups': ['fills'], 'fills': fills(Camera(req), req, meshes['coplanar'])}})
    req = request((4, -5, 3), {})
    cases.append({'name': 'shaded-cylinder-seam-backings', 'mesh': 'cylinder', 'request': req, 'expected': {'groups': ['fills', 'visible-lines'], 'backings': 6}})
    return {
        'notes': [
            'Mesh positions are in the z-up scene frame of the request; no conversion. Triangles are counterclockwise seen from outside. Colors are sRGB hex.',
            'uvSphere: north pole (0,0,r); for k in 1..rings-1 and j in 0..segments-1 the vertex (r sin t cos p, r sin t sin p, r cos t) with t = pi k / rings, p = 2 pi j / segments; south pole. 2 segments (rings - 1) outward triangles.',
            'A request is completed with assetUrl and format "svg". expected.groups are the ids of the top level groups in document order. Line and fill entries are per target layer; length, area in pixels (tolerance 1 px or 1 percent, the larger). polylines counts M commands, closed counts Z commands. loops counts subpaths of the fill path.',
            'An outline span shorter than 2 px that is not a whole segment stays visible, as in the visibility kernel.',
            'Group ids: background, fills, hidden-lines, visible-lines, outline-lines. Target groups inside them: {fills|hidden-lines|visible-lines|outline-lines}-layer-{target index}; transparent sheets above the opaque fills: fills-sheet-{level}-layer-{target index}.',
            'Fill paths: one per paint and target layer, fill-rule evenodd. Line paths: one per class and target layer. A target group has inkscape:label and data-layer; a drawing with only the unnamed layer has none.',
        ],
        'meshes': meshes,
        'cases': cases,
    }

FIXTURE.parent.mkdir(parents=True, exist_ok=True)
data = build()
del data['meshes']['tent']
FIXTURE.write_text(json.dumps(data, separators=(',', ':')).replace('},{"name"', '},\n{"name"').replace('],"cases":[', '],\n"cases":['), encoding='utf-8')
for case in data['cases']:
    print(case['name'], json.dumps(case['expected'])[:400])
