#!/usr/bin/env python
"""Applies the meshing-control document schema (contract: ../gap-analysis-and-contract.md) to a fem JSON schema file.

usage: python -I schema_patch.py <2d|3d> <schema.json> [--mesh-property]

Patches, in place and idempotently: every object titled FemAnalysisSettings gains the solver fields; with --mesh-property the document root gains
the optional `mesh` property and the $defs gain FemMeshSettings, FemSingularitySettings, FemAdaptiveSettings, FemMeshSize and FemMeshTarget.
"""
import json, sys, io

def tr(en, de): return {"en": en, "de": de}

def ui(widget, label, group, order, description=None, **extra):
    node = {"widget": widget, "role": "value", "label": label}
    if description: node["description"] = description
    node.update(extra)
    node["group"] = group
    node["order"] = order
    return node

def number(label, group, order, default=None, description=None, unit=None, step=None, precision=None, **schema):
    out = {"type": "number", "format": "double"}
    out.update(schema)
    if default is not None: out["default"] = default
    extra = {}
    if unit: extra["unit"] = unit
    if step is not None: extra["step"] = step
    if precision is not None: extra["precision"] = precision
    out["x-semio-ui"] = ui("stepper", label, group, order, description, **extra)
    return out

def integer(label, group, order, default=None, description=None, **schema):
    out = {"type": "integer", "format": "uint32"}
    out.update(schema)
    if default is not None: out["default"] = default
    out["x-semio-ui"] = ui("stepper", label, group, order, description, step=1, precision=0)
    return out

def choice(label, group, order, options, default, description=None):
    out = {"type": "string", "enum": list(options), "default": default}
    out["x-semio-ui"] = ui("select", label, group, order, description, options=options)
    return out

def toggle(label, group, order, default, description=None):
    return {"type": "boolean", "default": default, "x-semio-ui": ui("toggle", label, group, order, description)}

def record(title, label, properties, required=(), order=20):
    out = {"title": title, "type": "object", "additionalProperties": False}
    if required: out["required"] = list(required)
    out["properties"] = properties
    out["x-semio-ui"] = {"role": "value", "label": label, "group": "record", "order": order}
    return out

def analysis_properties(dim):
    props = {
        "solver": choice(tr("Solver", "Löser"), "analysis", 40, {"direct": tr("Direct (sparse LDLT)", "Direkt (dünnbesetztes LDLT)"), "iterative": tr("Iterative (conjugate gradients)", "Iterativ (konjugierte Gradienten)")}, "direct", tr("Linear solver of the static analysis.", "Linearer Löser der statischen Berechnung.")),
        "tolerance": number(tr("Solver tolerance", "Löser-Toleranz"), "analysis", 50, 1e-8, tr("Relative residual at which the iterative solver stops.", "Relatives Residuum, bei dem der iterative Löser anhält."), step=1e-9, precision=10, exclusiveMinimum=0),
        "maxIterations": integer(tr("Solver iteration limit", "Iterationsgrenze des Lösers"), "analysis", 60, 10000, tr("Maximum number of iterations of the iterative solver.", "Höchstzahl der Iterationen des iterativen Lösers."), minimum=1),
        "preconditioner": choice(tr("Preconditioner", "Vorkonditionierer"), "analysis", 70, {"jacobi": tr("Jacobi", "Jacobi"), "ssor": tr("SSOR", "SSOR")}, "ssor", tr("Preconditioner of the iterative solver.", "Vorkonditionierer des iterativen Lösers.")),
        "residualLimit": number(tr("Residual limit", "Residuumsgrenze"), "analysis", 80, 1e-6, tr("Largest relative equilibrium residual a solution may have; above it the solve fails.", "Größtes relatives Gleichgewichtsresiduum einer Lösung; darüber schlägt die Berechnung fehl."), step=1e-7, precision=9, exclusiveMinimum=0),
        "eigenTolerance": number(tr("Eigenvalue tolerance", "Eigenwert-Toleranz"), "analysis", 90, 1e-6, tr("Convergence tolerance of the vibration and buckling eigen solver.", "Konvergenztoleranz des Eigenwertlösers für Schwingung und Knicken."), step=1e-7, precision=9, exclusiveMinimum=0),
        "eigenMaxIterations": integer(tr("Eigenvalue iteration limit", "Iterationsgrenze der Eigenwerte"), "analysis", 100, 30, tr("Maximum number of iterations of the eigen solver.", "Höchstzahl der Iterationen des Eigenwertlösers."), minimum=1),
    }
    if dim == "2d":
        props["formulation"] = choice(tr("Plane formulation", "Ebenes Modell"), "analysis", 110, {"planeStress": tr("Plane stress", "Ebener Spannungszustand"), "planeStrain": tr("Plane strain", "Ebener Verzerrungszustand")}, "planeStress", tr("Plane idealisation of plate regions.", "Ebene Idealisierung der Scheibenbereiche."))
    return props

def target_variant(kind, label, ref_kind=None, point_dim=None):
    props = {"kind": {"const": kind, "x-semio-ui": {"widget": "hidden", "role": "discriminator", "label": tr("Target type", "Zielart")}}}
    required = ["kind"]
    if ref_kind:
        props["id"] = {"type": "string", "minLength": 1, "x-semio-ui": {"widget": "reference", "role": "target", "label": tr("Target", "Ziel"), "ref": {"kind": ref_kind, "domain": "fem2d" if ref_kind != "solid" else "fem3d", "granularity": ref_kind}, "group": "target", "order": 20}}
        required.append("id")
    else:
        props["at"] = {"type": "array", "items": {"type": "number", "format": "double"}, "minItems": point_dim, "maxItems": point_dim, "x-semio-ui": {"role": "value", "label": tr("Point", "Punkt"), "description": tr("Coordinates in m.", "Koordinaten in m."), "unit": "m", "group": "target", "order": 20}}
        required.append("at")
    return {"type": "object", "additionalProperties": False, "required": required, "properties": props, "x-semio-ui": {"label": label}}

def mesh_defs(dim):
    three = dim == "3d"
    order_options = {"linear": tr("Linear (Tri3 / Tet4)" if three else "Linear (Tri3)", "Linear (Tri3 / Tet4)" if three else "Linear (Tri3)")}
    if not three: order_options["quadratic"] = tr("Quadratic (Tri6)", "Quadratisch (Tri6)")
    area_ref = "solid" if three else "region"
    area_label = (tr("Solid", "Volumenkörper") if three else tr("Region", "Bereich"))
    variants = [
        target_variant("node", tr("At a node", "An einem Knoten"), "node"),
        target_variant("element", tr("Along a member or edge", "Entlang eines Stabes oder einer Kante"), "element"),
        target_variant(area_ref, tr("Over a solid", "Über einem Volumenkörper") if three else tr("Over a region", "Über einem Bereich"), area_ref),
        target_variant("point", tr("At a point", "An einem Punkt"), None, 3 if three else 2),
    ]
    settings_props = {
        "order": choice(tr("Element order", "Elementordnung"), "mesh", 10, order_options, "linear", tr("Linear elements, or quadratic elements with mid-side nodes.", "Lineare Elemente oder quadratische Elemente mit Seitenmittenknoten.") if not three else tr("Linear tetrahedra; quadratic tetrahedra follow once they exist.", "Lineare Tetraeder; quadratische Tetraeder folgen, sobald sie existieren.")),
        "size": number(tr("Global mesh size", "Globale Netzweite"), "mesh", 20, None, tr("Target edge length of all elements; a region's or solid's own mesh size overrides it.", "Angestrebte Kantenlänge aller Elemente; die Netzweite eines Bereichs oder Volumenkörpers hat Vorrang."), "m", 0.01, 3, exclusiveMinimum=0),
        "minSize": number(tr("Smallest mesh size", "Kleinste Netzweite"), "mesh", 30, 0.001, tr("Lower bound for any local size.", "Untere Grenze jeder lokalen Netzweite."), "m", 0.001, 4, exclusiveMinimum=0),
        "maxSize": number(tr("Largest mesh size", "Größte Netzweite"), "mesh", 40, 10.0, tr("Upper bound for any local size; at least the smallest size.", "Obere Grenze jeder lokalen Netzweite; mindestens die kleinste Netzweite."), "m", 0.1, 3, exclusiveMinimum=0),
        "growthRate": number(tr("Growth rate", "Wachstumsrate"), "mesh", 50, 1.3, tr("Largest ratio of neighbouring element sizes (grading).", "Größtes Verhältnis benachbarter Elementgrößen (Abstufung)."), None, 0.05, 2, minimum=1),
        "minAngle": number(tr("Minimum angle", "Mindestwinkel"), "mesh", 60, 25.0, tr("Quality target of the smallest triangle angle.", "Qualitätsziel für den kleinsten Dreieckswinkel."), "deg", 1, 1, minimum=0, maximum=33),
        "maxElements": integer(tr("Element budget", "Elementbudget"), "mesh", 70, 50000, tr("Refinement stops at this count and the mesh is marked truncated.", "Die Verfeinerung endet bei dieser Anzahl und das Netz gilt als gekürzt."), minimum=1),
        "smoothingIterations": integer(tr("Smoothing iterations", "Glättungsdurchläufe"), "mesh", 80, 3, tr("Laplacian smoothing passes that improve element quality.", "Laplace-Glättungsdurchläufe, die die Elementqualität verbessern."), minimum=0, maximum=20),
        "singularities": {"$ref": "#/$defs/FemSingularitySettings", "default": {}},
        "adaptive": {"$ref": "#/$defs/FemAdaptiveSettings", "default": {}},
        "sizes": {"type": "array", "default": [], "items": {"$ref": "#/$defs/FemMeshSize"}, "x-semio-ui": {"role": "value", "label": tr("Local mesh sizes", "Lokale Netzweiten"), "description": tr("Target element sizes at nodes, members, areas or points.", "Angestrebte Elementgrößen an Knoten, Stäben, Flächen oder Punkten."), "group": "mesh", "order": 110}},
    }
    singular = {
        "mode": choice(tr("Singularity handling", "Singularitätsbehandlung"), "mesh", 10, {"off": tr("Off", "Aus"), "detect": tr("Detect", "Erkennen"), "refine": tr("Refine", "Verfeinern")}, "refine", tr("Detect or refine around re-entrant corners, point loads and point supports.", "Einspringende Ecken, Punktlasten und Punktlager erkennen oder verfeinern.")),
        "cornerAngle": number(tr("Re-entrant corner angle", "Winkel einspringender Ecken"), "mesh", 20, 200.0, tr("An interior angle at or above this counts as re-entrant.", "Ein Innenwinkel ab diesem Wert gilt als einspringend."), "deg", 1, 1, exclusiveMinimum=180, exclusiveMaximum=360),
        "sizeRatio": number(tr("Local size ratio", "Verhältnis der lokalen Netzweite"), "mesh", 30, 0.2, tr("Local size as a ratio of the surrounding size.", "Lokale Netzweite als Verhältnis zur umgebenden Netzweite."), None, 0.05, 2, exclusiveMinimum=0, maximum=1),
        "radius": number(tr("Refinement radius", "Verfeinerungsradius"), "mesh", 40, None, tr("Refinement grades out to this radius; default is three times the surrounding size.", "Die Verfeinerung läuft bis zu diesem Radius aus; Standard ist das Dreifache der umgebenden Netzweite."), "m", 0.01, 3, exclusiveMinimum=0),
        "pointLoads": toggle(tr("Refine at point loads", "Bei Punktlasten verfeinern"), "mesh", 50, True),
        "pointSupports": toggle(tr("Refine at point supports", "Bei Punktlagern verfeinern"), "mesh", 60, True),
    }
    adaptive = {
        "enabled": toggle(tr("Adaptive refinement", "Adaptive Verfeinerung"), "mesh", 10, False, tr("Refines the mesh until the estimated error reaches the target.", "Verfeinert das Netz, bis der geschätzte Fehler das Ziel erreicht.")),
        "targetError": number(tr("Target error", "Zielfehler"), "mesh", 20, 5.0, tr("Relative energy-norm error in percent.", "Relativer Fehler der Energienorm in Prozent."), "%", 0.5, 1, exclusiveMinimum=0, exclusiveMaximum=100),
        "maxIterations": integer(tr("Adaptive iterations", "Adaptive Durchläufe"), "mesh", 30, 3, tr("Maximum number of refinement passes.", "Höchstzahl der Verfeinerungsdurchläufe."), minimum=1, maximum=10),
    }
    size = {
        "id": {"type": "string", "minLength": 1, "x-semio-ui": {"widget": "text", "role": "value", "label": tr("ID", "ID"), "description": tr("Unique id of the record.", "Eindeutige ID des Eintrags."), "group": "identity", "order": 10}},
        "target": {"$ref": "#/$defs/FemMeshTarget"},
        "size": number(tr("Mesh size", "Netzweite"), "mesh", 30, None, tr("Target edge length at the target.", "Angestrebte Kantenlänge am Ziel."), "m", 0.01, 3, exclusiveMinimum=0),
        "radius": number(tr("Radius", "Radius"), "mesh", 40, None, tr("Distance over which the size grades out to its surroundings.", "Abstand, über den die Netzweite zur Umgebung ausläuft."), "m", 0.01, 3, exclusiveMinimum=0),
    }
    settings = record("FemMeshSettings", tr("Mesh settings", "Netzeinstellungen"), settings_props, order=30)
    settings["description"] = "Meshing controls. Every field is optional and takes its default when absent; a local size's `target` must name an existing node, element and region (solid in 3D) or a free point."
    return {
        "FemMeshSettings": settings,
        "FemSingularitySettings": record("FemSingularitySettings", tr("Singularities", "Singularitäten"), singular, order=31),
        "FemAdaptiveSettings": record("FemAdaptiveSettings", tr("Adaptive refinement", "Adaptive Verfeinerung"), adaptive, order=32),
        "FemMeshSize": record("FemMeshSize", tr("Local mesh size", "Lokale Netzweite"), size, ["id", "target", "size"], order=33),
        "FemMeshTarget": {"title": "FemMeshTarget", "oneOf": variants, "x-semio-ui": {"role": "value", "label": tr("Target", "Ziel"), "group": "target", "order": 20}},
    }

def patch_analysis(node, dim, counter):
    if isinstance(node, dict):
        if node.get("title") == "FemAnalysisSettings" and "properties" in node:
            for name, schema in analysis_properties(dim).items():
                node["properties"].setdefault(name, schema)
            counter[0] += 1
        for value in node.values(): patch_analysis(value, dim, counter)
    elif isinstance(node, list):
        for value in node: patch_analysis(value, dim, counter)

def main():
    dim, path = sys.argv[1], sys.argv[2]
    raw = open(path, encoding="utf8", newline="").read()
    doc = json.loads(raw)
    counter = [0]
    patch_analysis(doc, dim, counter)
    if "--mesh-property" in sys.argv:
        doc["properties"].setdefault("mesh", {"$ref": "#/$defs/FemMeshSettings", "x-semio-state": "artifact"})
        for name, schema in mesh_defs(dim).items(): doc["$defs"].setdefault(name, schema)
    out = json.dumps(doc, indent=2, ensure_ascii=False) + "\n"
    open(path, "w", encoding="utf8", newline="").write(out)
    print(f"{path}: patched {counter[0]} analysis objects", file=sys.stderr)

main()
