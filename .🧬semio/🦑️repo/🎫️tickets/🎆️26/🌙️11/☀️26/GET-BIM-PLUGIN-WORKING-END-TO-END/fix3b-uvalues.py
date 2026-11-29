import importlib.util, json, math, sys
from pathlib import Path
from shapely.geometry import Point, Polygon

S = Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
spec = importlib.util.spec_from_file_location("energy_oracle", S / "🧪️tests/🌡️infer-bim-1-energy/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
sys.modules["energy_oracle"] = oracle
spec.loader.exec_module(oracle)


def ring(vertices):
    return Polygon([oracle.xy(v["point"]) for v in vertices])


def slab_at(snapshot, storey, point, holes):
    best = None
    for sid, slab in snapshot["slabs"].items():
        if slab["storey"] != storey:
            continue
        shape = ring(slab["boundary"])
        if holes:
            shape = shape.difference(shapely_union([ring(h) for h in slab["holes"]]))
        if shape.contains(Point(point)):
            layers = oracle.layers_of(snapshot, "slab_types", slab["slab_type"])
            thick = math.fsum(l["thickness"] for l in layers)
            if best is None or thick > best[0]:
                best = (thick, sid, layers)
    return best


def shapely_union(shapes):
    from shapely.ops import unary_union
    return unary_union(shapes) if shapes else Polygon()


def surfaces(snapshot, model, holes):
    out = []
    for sid, space in snapshot["spaces"].items():
        face = model.room[sid]
        if face is None:
            continue
        storey = space["storey"]
        for up in (False, True):
            other = oracle.neighbour(snapshot, storey, up)
            parts = []
            if other is not None:
                for oid, row in snapshot["spaces"].items():
                    if row["storey"] == other and model.room[oid] is not None:
                        piece = face.intersection(model.room[oid])
                        if piece.area > 1e-4:
                            parts.append((oid, piece))
            rest = face.difference(shapely_union([model.room[o] for o, _ in parts])) if parts else face
            if rest.area > 1e-4 or not parts:
                parts.append((None, rest))
            on_datum = oracle.elevation(snapshot, storey) <= 1e-9
            for oid, piece in parts:
                if piece.area <= 1e-4:
                    continue
                pieces = list(piece.geoms) if hasattr(piece, "geoms") else [piece]
                for p in pieces:
                    if p.area <= 1e-4:
                        continue
                    pt = p.representative_point().coords[0]
                    if oid is None:
                        boundary = "ground" if (not up and other is None and on_datum) else "exterior"
                    else:
                        boundary = "adiabatic" if model.climate_equal(sid, oid) else "adjacent"
                    far = "room" if oid is not None else boundary
                    holder = layers = None
                    if up:
                        b = slab_at(snapshot, other, pt, holes) if other is not None else None
                        if b:
                            holder, layers = ("slab", b[1]), b[2]
                        else:
                            for rid, roof in sorted(snapshot.get("roofs", {}).items()):
                                if roof["storey"] == storey and ring(roof["footprint"]).contains(Point(pt)):
                                    holder, layers = ("roof", rid), oracle.layers_of(snapshot, "roof_types", roof["roof_type"])
                                    break
                    else:
                        b = slab_at(snapshot, storey, pt, holes)
                        if b:
                            holder, layers = ("slab", b[1]), b[2]
                    u = oracle.transmittance(snapshot, layers, "up" if up else "down", far) if layers else None
                    out.append((sid, "ceiling" if up else "floor", holder, p.area, u, boundary, pt))
    return out


def weighted(rows):
    acc = {}
    for sid, kind, holder, area, u, boundary, pt in rows:
        if holder and u is not None:
            a = acc.setdefault(holder, [0.0, 0.0])
            a[0] += u * area
            a[1] += area
    return {h: (a[0] / a[1], a[1]) for h, a in acc.items()}


def run(path):
    snapshot = json.load(open(path))
    model = oracle.Model(snapshot)
    for holes in (False, True):
        rows = surfaces(snapshot, model, holes)
        print("slab holes respected" if holes else "slab holes ignored (oracle, new covered_by fallback)")
        for holder, (u, area) in sorted(weighted(rows).items()):
            print("  %s %s U=%.9f area=%.3f" % (holder[0], holder[1], u, area))
        missing = [(r[0], r[1], round(r[3], 3)) for r in rows if r[2] is None or r[4] is None]
        print("  no construction:", missing)
    return snapshot, model


if __name__ == "__main__":
    run(sys.argv[1])
