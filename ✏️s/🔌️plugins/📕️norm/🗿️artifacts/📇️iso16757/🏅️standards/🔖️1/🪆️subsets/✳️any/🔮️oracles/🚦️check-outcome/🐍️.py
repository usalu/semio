"""🚦️ Independent ISO 16757 document oracle: a committed snapshot (JSON on stdin or a path) to the status and utilisation of the script execution capacity and of the rows that a missing entry keeps open, `{"checks":[{"id","status","utilization","path"}]}`.

Written from the check descriptions in exact fractions; imports nothing from the Rust it judges. The ceilings of one million steps, 1000 levels and ten seconds bound this project's script sandbox, they are not values of the standard.

None of these rows confirms a requirement read in its clause: consistent entries are information (`info`, utilisation 0), contradicting ones an input error (`fail`).

A missing entry never passes a row: the row stays open (`unverifiedBasis`, utilisation 0) and names the field, unless the entries that are there already prove a failure. A row without a utilisation of its own carries `None`.
"""

import ast
import json
import math
import operator
import re
import sys
from fractions import Fraction

CEILINGS = {"maxSteps": 1_000_000, "maxRecursion": 1_000, "timeoutMs": 10_000}
DIMENSIONED = "m mm cm m2 m² m3 m³ l kg g s min h K °C Pa kPa bar N J kWh W kW m3/h m³/h l/s".split()
SIDES = {"box": ("width", "height", "depth"), "cylinder": ("radius", "height"), "sphere": ("radius",)}
TEXTS = {"text": "value", "identifier": "value", "enumeration": "value", "controlled": "value", "reference": "targetId"}


def blank(text):
    return not text.strip()


def missing(value):
    """🕳️ Nothing is entered; "not applicable" is an entry and a single 0 is a number."""
    kind = value["kind"]
    if kind in TEXTS:
        return blank(value[TEXTS[kind]])
    if kind == "null":
        return value["state"] != "NotApplicable"
    if kind == "range":
        return value["min"] == value["max"] == 0
    return kind == "list" and (not value["items"] or any(map(missing, value["items"])))


def zero(value):
    return value["kind"] in ("decimal", "integer", "quantity") and value["value"] == 0


OPERATIONS = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv}


def calculated(source, inputs):
    """🧮️ The exact value of a calculation, or nothing where the source is none."""
    def value(node):
        if isinstance(node, ast.BinOp) and type(node.op) in OPERATIONS:
            return OPERATIONS[type(node.op)](value(node.left), value(node.right))
        if isinstance(node, ast.Name) and inputs.get(node.id, {}).get("kind") in ("decimal", "integer"):
            return Fraction(str(inputs[node.id]["value"]))
        if isinstance(node, ast.Constant) and type(node.value) in (int, float):
            return Fraction(ast.get_source_segment(source.strip(), node))
        raise ValueError(source)

    try:
        return value(ast.parse(source.strip(), mode="eval").body)
    except (SyntaxError, ValueError, ZeroDivisionError):
        return None


def leaves(path, value):
    """🍃️ The value itself or, for a list with items, each of them."""
    if value["kind"] == "list" and value["items"]:
        return [leaf for index, item in enumerate(value["items"]) for leaf in leaves(f"{path}.items[{index}]", item)]
    return [(path, value)]


def judge(failed, open_paths, passed_path, failed_path=None):
    """⚖️ A proven input error first, then the first missing entry, then information."""
    if failed:
        return "fail", failed_path
    return ("unverifiedBasis", open_paths[0]) if open_paths else ("info", passed_path)


class Reading:
    """📖️ The rows of one document."""

    def __init__(self, document):
        self.document, self.rows, self.fitting, self.recordings = document, {}, [], {}
        self.catalogue, self.dictionary = document["catalogue"], document["dictionary"]

    def put(self, name, verdict, utilisation=None):
        status, path = verdict
        self.rows[name] = {"id": name, "status": status, "utilization": 0.0 if status in ("info", "unverifiedBasis") else utilisation, "path": path}

    def evaluate(self):
        for section in (self.capacity, self.identifiers, self.names, self.products, self.definitions, self.selection, self.structure, self.typed_values, self.geometry, self.spaces, self.part_number):
            section()
        return {"checks": list(self.rows.values())}

    def capacity(self):
        """📋️ A script needs a positive amount of each limit; above a ceiling of the application, which the standard does not know, the row stays open."""
        limits = self.document["scriptLimits"]
        load = max(Fraction(limits[name], ceiling) for name, ceiling in CEILINGS.items())
        beyond = [f"scriptLimits.{name}" for name, ceiling in CEILINGS.items() if limits[name] > ceiling]
        self.put("iso16757.5.8.scriptLimits.capacity", judge(any(limits[name] <= 0 for name in CEILINGS), beyond, "scriptLimits", "scriptLimits"), float(load))
        for row, name in (("steps", "maxSteps"), ("recursion", "maxRecursion"), ("timeout", "timeoutMs")):
            self.put(f"iso16757.5.8.scriptLimits.{row}", judge(limits[name] <= 0, [], f"scriptLimits.{name}", f"scriptLimits.{name}"), 0.0)

    def identifiers(self):
        catalogue = self.catalogue
        found = [("catalogue.id", catalogue["id"]), ("catalogue.manufacturer.id", catalogue["manufacturer"]["id"])]
        for name in ("productGroups", "productClasses", "productSeries", "products", "propertyDefinitions", "productIndexes"):
            for index, entry in enumerate(catalogue[name]):
                found.append((f"catalogue.{name}[{index}].id", entry["id"]))
                found += [(f"catalogue.{name}[{index}].variants[{place}].id", variant["id"]) for place, variant in enumerate(entry.get("variants", []))]
        unnamed = [path for path, identifier in found if blank(identifier)]
        if unnamed:
            self.put("iso16757.1.3.1.uniqueIds", judge(False, unnamed, None))

    def names(self):
        catalogue = self.catalogue
        owners = [("catalogue", "catalogue.metadata.names", catalogue["metadata"]["names"]), (catalogue["manufacturer"]["id"], "catalogue.manufacturer.names", catalogue["manufacturer"]["names"])]
        for name in ("productGroups", "productClasses", "productSeries", "products", "propertyDefinitions"):
            owners += [(entry["id"], f"catalogue.{name}[id={entry['id']}].names", entry["names"]) for entry in catalogue[name]]
        entries = lambda path, names: [(f"{path}.preferred", names["preferred"])] + [(f"{path}.alternatives[{index}]", name) for index, name in enumerate(names["alternatives"])]
        required = {name["locale"] for _, name in entries("", owners[0][2]) if not blank(name["locale"])}
        silent = [f"{place}.locale" for _, path, names in owners for place, name in entries(path, names) if blank(name["locale"])]
        failed = False
        for owner, path, names in owners:
            spoken = {name["locale"] for _, name in entries(path, names) if not blank(name["text"])}
            for locale in required - spoken:
                failed = True
                self.put(f"iso16757.1.5.1.name.{owner}.{locale}", ("fail", path))
        if silent or not failed:
            self.put("iso16757.1.5.1.names", judge(False, silent, "catalogue"))

    def products(self):
        classes = {entry["id"]: entry for entry in self.catalogue["productClasses"]}
        series = {entry["id"]: entry for entry in self.catalogue["productSeries"]}
        definitions = {entry["id"]: entry for entry in self.catalogue["propertyDefinitions"]}
        limits = {entry["id"]: entry for entry in self.dictionary["properties"]}
        for product in self.catalogue["products"]:
            named = [(f"product:{product['id']}", entry) for entry in product["staticProperties"]] + [(f"variant:{variant['id']}", entry) for variant in product["variants"] for entry in variant["propertyValues"]]
            for scope, entry in named:
                self.recordings[scope, entry["definitionId"]] = self.recordings.get((scope, entry["definitionId"]), 0) + 1
        located = [(f"catalogue.productSeries[id={entry['id']}].sharedPropertyValues.{name}", value) for entry in series.values() for name, value in entry["sharedPropertyValues"].items()]
        for owner, entry in series.items():
            for name, value in entry["sharedPropertyValues"].items():
                self.recorded(f"series:{owner}", f"catalogue.productSeries[id={owner}].sharedPropertyValues.{name}", name, value, definitions, limits)
        for product in self.catalogue["products"]:
            base = f"catalogue.products[id={product['id']}]"
            values = [(f"product:{product['id']}", f"{base}.staticProperties[{index}].value", entry) for index, entry in enumerate(product["staticProperties"])]
            for variant in product["variants"]:
                values += [(f"variant:{variant['id']}", f"{base}.variants[id={variant['id']}].propertyValues[{index}].value", entry) for index, entry in enumerate(variant["propertyValues"])]
            located += [(path, entry["value"]) for _, path, entry in values]
            owner = classes.get(series.get(product["seriesId"], {}).get("classId"), {})
            for name in owner.get("requiredPropertyIds", []):
                general = any(entry["definitionId"] == name for entry in product["staticProperties"])
                absent = not general and (not product["variants"] or any(all(entry["definitionId"] != name for entry in variant["propertyValues"]) for variant in product["variants"]))
                empty = [path for _, path, entry in values if entry["definitionId"] == name and missing(entry["value"])]
                if absent or empty:
                    self.put(f"iso16757.1.5.2.required.{product['id']}.{name}", judge(absent, empty, None, f"{base}.staticProperties"))
            for scope, path, entry in values:
                self.recorded(scope, path, entry["definitionId"], entry["value"], definitions, limits)
            located += self.domains(product, base)
        broken = any(row["status"] != "info" for name, row in self.rows.items() if name.startswith("iso16757.1.5.3."))
        if self.fitting and all(self.fitting) and not broken:
            self.put("iso16757.1.5.3.values", ("info", "catalogue"))
        located += [(f"selection.constraints[{index}].value", entry["value"]) for index, entry in enumerate(self.document["selection"]["constraints"])]
        located += [(f"partNumberInputs.{name}", value) for name, value in self.document["partNumberInputs"].items()]
        for path, value in (leaf for place, entry in located for leaf in leaves(place, entry)):
            if missing(value):
                self.put(f"iso16757.1.6.valueEntry.{path}", judge(False, [path], None))

    def recorded(self, scope, path, name, value, definitions, limits):
        if self.recordings.get((scope, name), 1) > 1:
            scope = f"{scope}@{path}"
        unit = definitions.get(name, {}).get("unit")
        typed = unit and value["unit"]["dimension"] == unit["dimension"] if value["kind"] == "quantity" else unit is None or value["kind"] in ("decimal", "integer", "null")
        self.fitting.append(name in definitions and bool(typed))
        if missing(value):
            self.put(f"iso16757.1.5.3.values.{scope}.{name}", judge(False, [path], None))
        elif name in definitions:
            self.limits(scope, name, value, definitions[name], limits.get(definitions[name]["dictionaryPropertyId"]))

    def limits(self, scope, name, value, definition, entry):
        """🚧️ A recorded value against the limits of its dictionary property, each number brought to SI first."""
        for limit in entry["valueConstraints"] if entry else []:
            allowed = [text for text in limit["allowedValues"] if not blank(text)]
            if limit["min"] is None and limit["max"] is None and not allowed:
                continue
            for _, leaf in leaves("", value):
                kind = leaf["kind"]
                ends = {"value": (leaf["value"],) * 2} if kind in ("decimal", "integer", "quantity") else {"value": (leaf["min"], leaf["max"])} if kind == "range" else {}
                own, common = leaf.get("unit") or definition["unit"], entry["unit"]
                if ends and own and common and own["dimension"] != common["dimension"]:
                    self.put(f"iso16757.1.5.3.values.{scope}.{name}", ("unverifiedBasis", f"catalogue.propertyDefinitions[id={name}].unit"))
                    return
                scale = Fraction(str(own["siFactor"])) / Fraction(str(common["siFactor"])) if own and common else 1
                for low, high in ends.values():
                    if limit["min"] is not None and Fraction(str(low)) * scale < Fraction(str(limit["min"])):
                        self.put(f"iso16757.1.5.3.min.{scope}.{name}", ("fail", None))
                    if limit["max"] is not None and Fraction(str(high)) * scale > Fraction(str(limit["max"])):
                        self.put(f"iso16757.1.5.3.max.{scope}.{name}", ("fail", None), float(Fraction(str(high)) * scale / Fraction(str(limit["max"]))) if limit["max"] else None)
                if not allowed or kind == "range":
                    continue
                numbers = [Fraction(text) for text in allowed if re.fullmatch(r"-?[0-9]+([.][0-9]+)?", text)]
                known = Fraction(str(leaf["value"])) * scale in numbers if ends else leaf.get("value") in allowed if kind in ("text", "identifier", "enumeration", "controlled") else True
                if not known:
                    self.put(f"iso16757.1.5.3.enum.{scope}.{name}", ("fail", None), 2.0)

    def domains(self, product, base):
        located, domains = [], {}
        for index, domain in enumerate(product["parameterDomains"]):
            place, name, allowed, default = f"{base}.parameterDomains[{index}]", domain["parameterId"], domain["allowedValues"], domain["defaultValue"]
            domains.setdefault(name, (place, allowed))
            for rank, value in enumerate(allowed):
                path = f"{place}.allowedValues[{rank}]"
                located.append((path, value))
                self.put(f"iso16757.1.6.paramAllowed.{product['id']}.{name}.{rank}", judge(False, [path] * missing(value), path))
            if default is not None:
                path = f"{place}.defaultValue"
                located.append((path, default))
                self.put(f"iso16757.1.6.paramDefault.{product['id']}.{name}", judge(default not in allowed, [path] * missing(default), path, path))
        for variant in product["variants"]:
            for name, value in variant["parameterValues"].items():
                path = f"{base}.variants[id={variant['id']}].parameterValues.{name}"
                located.append((path, value))
                place, allowed = domains.get(name, (None, []))
                unset = [path] * missing(value) + ([f"{base}.parameterDomains"] if place is None else [f"{place}.allowedValues"] * (not allowed))
                self.put(f"iso16757.1.6.1.domain.{product['id']}.{variant['id']}.{name}", judge(bool(allowed) and value not in allowed, unset, path, path))
        return located

    def definitions(self):
        for definition in self.catalogue["propertyDefinitions"]:
            place, (low, high) = f"catalogue.propertyDefinitions[id={definition['id']}]", (definition["cardinality"]["min"], definition["cardinality"]["max"])
            self.put(f"iso16757.1.6.cardinality.{definition['id']}", judge(high is not None and low > high, [f"{place}.cardinality.max"] * (high == 0), f"{place}.cardinality.min", f"{place}.cardinality.min"))
            if self.measured(definition["unit"]):
                self.put(f"iso16757.1.6.unitDim.{definition['id']}", judge(False, [f"{place}.unit.dimension"] * self.exponents_missing(definition["unit"]), f"{place}.unit.dimension.length"))
        for entry in self.dictionary["properties"]:
            place = f"dictionary.properties[id={entry['id']}]"
            if entry["unit"] is None or self.measured(entry["unit"]):
                self.put(f"iso16757.4.5.1.property.{entry['id']}", judge(False, [f"{place}.unit.dimension"] * self.exponents_missing(entry["unit"]), f"{place}.dataType"))
            for index, limit in enumerate(entry["valueConstraints"]):
                low, high, path = limit["min"], limit["max"], f"{place}.valueConstraints[{index}]"
                unset = [path] if low is None and high is None and all(map(blank, limit["allowedValues"])) else [f"{path}.min"] * (low == 0 and high == 0)
                if low is not None or high is not None or unset:
                    self.put(f"iso16757.4.5.1.constraint.{entry['id']}.{index}", judge(None not in (low, high) and low > high, unset, f"{path}.min", f"{path}.min"))

    @staticmethod
    def measured(unit):
        return unit is not None and not blank(unit["symbol"]) and unit["siFactor"] > 0

    @staticmethod
    def exponents_missing(unit):
        return unit is not None and unit["symbol"].strip() in DIMENSIONED and not any(unit["dimension"].values())

    def selection(self):
        request, unset = self.document["selection"], []
        for index, entry in enumerate(request["constraints"]):
            place, name = f"selection.constraints[{index}]", f"constraint-{index}" if blank(entry["id"]) else entry["id"]
            self.put(f"iso16757.1.4.2.constraintId.{name}", judge(False, [f"{place}.id"] * blank(entry["id"]), f"selection.constraints[id={name}].id"))
            doubtful = [f"{place}.value"] * (missing(entry["value"]) or entry["operator"] == "GreaterThan" and zero(entry["value"]))
            unset += doubtful
            self.put(f"iso16757.1.4.2.constraintVal.{name}", judge(False, doubtful, f"selection.constraints[id={name}].value"))
        matched = sum(self.matches(index, request) for index in self.catalogue["productIndexes"])
        name = "" if unset else {0: ".empty", 1: ""}.get(matched, ".ambiguous")
        self.put(f"iso16757.1.4.2.selection{name}", judge(False, unset, "selection"))

    def matches(self, index, request):
        product = next((entry for entry in self.catalogue["products"] if entry["id"] == index["productId"]), None)
        series = next((entry for entry in self.catalogue["productSeries"] if product and entry["id"] == product["seriesId"]), None)
        if not series or series["classId"] != request["classId"] or request["seriesId"] not in (None, series["id"]):
            return False
        variant = next((entry for entry in product["variants"] if entry["id"] == index["variantId"]), {"propertyValues": []})
        values = {}
        for entry in variant["propertyValues"] + product["staticProperties"] + [{"definitionId": name, "value": value} for name, value in series["sharedPropertyValues"].items()]:
            values.setdefault(entry["definitionId"], entry["value"])
        units = {entry["id"]: entry["unit"] for entry in self.catalogue["propertyDefinitions"]}
        return all(entry["propertyId"] in values and self.satisfies(values[entry["propertyId"]], entry, units.get(entry["propertyId"])) for entry in request["constraints"])

    @staticmethod
    def satisfies(value, entry, unit):
        """🎯️ Numbers of one dimension are compared in SI; a missing value and values of unlike kinds meet no condition."""
        operator, bound = entry["operator"], entry["value"]
        if missing(value) or missing(bound):
            return False

        def si(entered, own):
            return (Fraction(str(entered)) * Fraction(str(own["siFactor"])), own["dimension"]) if own else (Fraction(str(entered)), None)

        def number(entry):
            return si(entry["value"], entry.get("unit") or unit) if entry["kind"] in ("decimal", "integer", "quantity") else None

        left = number(value)
        if operator == "InRange":
            if bound["kind"] != "range" or left is None:
                return False
            low, high = (si(bound[end], bound["unit"] or unit) for end in ("min", "max"))
            return left[1] == low[1] and low[0] <= left[0] <= high[0]
        right, texts = number(bound), ("text", "identifier", "enumeration", "controlled")
        if left and right:
            return left[1] == right[1] and {"Equal": left[0] == right[0], "NotEqual": left[0] != right[0], "LessThan": left[0] < right[0], "GreaterThan": left[0] > right[0]}[operator]
        if operator not in ("Equal", "NotEqual") or left or right:
            return False
        if value["kind"] in texts and bound["kind"] in texts:
            return (value["value"] == bound["value"]) == (operator == "Equal")
        return value["kind"] == bound["kind"] and (value == bound) == (operator == "Equal")

    def structure(self):
        lists = ("subjects", "metaSubjects", "relationships", "properties", "controlledLists")
        unnamed = [f"dictionary.{name}[{index}].id" for name in lists for index, entry in enumerate(self.dictionary[name]) if blank(entry["id"])]
        subjects = [path for path in unnamed if path.startswith("dictionary.subjects")]
        if unnamed:
            self.put("iso16757.4.4.3.structure", judge(False, unnamed, None))
        if subjects:
            self.put("iso16757.4.5.1.mapping", judge(False, subjects, None))
        for entry in self.catalogue["descriptiveObjects"]:
            path = f"catalogue.descriptiveObjects[id={entry['id']}]"
            self.put(f"iso16757.4.media.{entry['id']}", judge(any(blank(entry[key]) for key in ("id", "mediaType", "uri")), [], path, f"{path}.uri"), 2.0)
        for entry in self.dictionary["relationships"]:
            low, high, path = entry["cardinality"]["min"], entry["cardinality"]["max"], f"dictionary.relationships[id={entry['id']}].cardinality.max"
            self.put(f"iso16757.4.4.relCard.{entry['id']}", judge(high is not None and low > high, [path] * (high == 0), path, path))
            known = {subject["id"] for subject in self.dictionary["subjects"]}
            path = f"dictionary.relationships[id={entry['id']}].targetId"
            self.put(f"iso16757.4.4.4.relationship.{entry['id']}", judge(not {entry["sourceId"], entry["targetId"]} <= known, [], path, path), 2.0)

    def geometry(self):
        for name, entry in self.document["geometry"]["objects"].items():
            place = f"geometry.objects.{name}"
            unnamed = [f"{place}.id"] * (blank(name) or blank(entry["id"]))
            unnamed += [f"{place}.{group}[{index}].id" for group in ("spaces", "surfaces", "ports") for index, part in enumerate(entry[group]) if blank(part["id"])]
            self.put(f"iso16757.2.5.1.objectId.{name}", judge(not blank(name) and not blank(entry["id"]) and name != entry["id"], unnamed, f"{place}.id", f"{place}.id"))
            for surface in entry["surfaces"]:
                extents = [high - low for low, high in zip(surface["bounds"]["min"], surface["bounds"]["max"])]
                named, wide = not blank(surface["purpose"]), min(extents) >= 0 and sum(extent > 0 for extent in extents) >= 2
                path = f"{place}.surfaces[id={surface['id']}]"
                self.put(f"iso16757.2.5.4.surface.{name}.{surface['id']}", judge(not (named and wide), [], path, f"{path}.{'bounds' if named else 'purpose'}"))
            if entry["shape"]:
                parts = self.primitives(f"{place}.shape", entry["shape"])
                flat = [[f"{path}.parameters.{side}" for side in SIDES.get(node["kind"], ()) if node["parameters"].get(side) == 0] for path, node in parts]
                if any(flat):
                    self.put(f"iso16757.2.7.1.volume.{name}", judge(all(flat), sum(flat, []), None))

    def primitives(self, path, node):
        """🧱️ The primitives of a body; a union of solids has volume as soon as one of them has all its sides."""
        if node["node"] == "transform":
            return self.primitives(f"{path}.child", node["child"])
        if node["node"] == "boolean":
            return [part for index, child in enumerate(node["children"]) for part in self.primitives(f"{path}.children[{index}]", child)]
        return [(path, node)] if node["node"] == "primitive" else []

    def typed_values(self):
        """🏷️ The kind of every recorded value (Part 4, 4.5.2) and its membership in the list it names (6.3.2); a missing value or list leaves both open."""
        kinds = {}
        for entry in self.catalogue["propertyDefinitions"]:
            kinds.setdefault(entry["id"], []).append((entry["kind"], entry["dictionaryPropertyId"]))
        linked = {}
        for entry in self.dictionary["properties"]:
            linked.setdefault(entry["id"], []).append(entry["kind"])
        found = []
        for series in self.catalogue["productSeries"]:
            base = f"catalogue.productSeries[id={series['id']}].sharedPropertyValues"
            found += [(f"series.{series['id']}.{name}", f"series.{series['id']}.{index}", name, value, f"{base}.{name}", base) for index, (name, value) in enumerate(sorted(series["sharedPropertyValues"].items()))]
        for product in self.catalogue["products"]:
            base = f"catalogue.products[id={product['id']}]"
            for group, place, entries in [(f"product.{product['id']}", f"{base}.staticProperties", product["staticProperties"])] + [(f"variant.{product['id']}.{variant['id']}", f"{base}.variants[id={variant['id']}].propertyValues", variant["propertyValues"]) for variant in product["variants"]]:
                found += [(f"{group}.{index}",) * 2 + (entry["definitionId"], entry["value"]) + (f"{place}[{index}]",) * 2 for index, entry in enumerate(entries)]
        lists = {}
        for entry in self.dictionary["controlledLists"]:
            lists.setdefault(entry["id"], []).append(entry)
        for kind_row, list_row, name, value, path, list_path in found:
            named = kinds.get(name, []) if not blank(name) else []
            sure = len(named) == 1 and (named[0][1] is None or linked.get(named[0][1]) == [named[0][0]])
            status = "unverifiedBasis" if missing(value) or not sure else {"Static": "pass", "Selection": "unverifiedBasis"}.get(named[0][0], "fail")
            self.put(f"iso16757.4.4.5.runtimeValue.{kind_row}", (status, path), 0.0)
            if value["kind"] == "controlled":
                offered = lists.get(value["listId"], []) if not blank(value["listId"]) and not blank(value["value"]) else []
                status = "unverifiedBasis" if len(offered) != 1 else "fail" if value["value"] not in offered[0]["values"] else "unverifiedBasis" if offered[0]["contextSubjectIds"] else "pass"
                self.put(f"iso16757.4.6.3.2.explicitValue.{list_row}", (status, list_path), 0.0)

    def solids(self, name, node, frame, path, values, seen):
        """🧊️ The primitives of a shape with every reference resolved, each as `(corners or rounds, cut, zero or negative sides, path, bound elsewhere)`; nothing where the shape cannot be resolved."""
        turn, shift = frame
        if node["node"] == "transform":
            angles = [math.radians(angle) for angle in node["rotationDeg"]]
            (a, b, c), (d, e, f) = map(math.cos, angles), map(math.sin, angles)
            own = [[c * b, c * e * d - f * a, c * e * a + f * d], [f * b, f * e * d + c * a, f * e * a - c * d], [-e, b * d, b * a]]
            moved = [shift[i] + sum(turn[i][j] * node["translation"][j] for j in range(3)) for i in range(3)]
            return self.solids(name, node["child"], ([[sum(turn[i][k] * own[k][j] for k in range(3)) for j in range(3)] for i in range(3)], moved), f"{path}.child", values, seen)
        if node["node"] == "reference":
            target = self.document["geometry"]["objects"].get(node["geometryId"])
            if node["geometryId"] in seen or not target or not target["shape"]:
                return None
            inner = self.solids(node["geometryId"], target["shape"], frame, f"geometry.objects.{node['geometryId']}.shape", {}, seen | {node["geometryId"]})
            foreign = f"geometry.objects.{node['geometryId']}.parameterBindings" if target["parameterBindings"] else None
            return inner and [part | {"foreign": part["foreign"] or foreign} for part in inner]
        if node["node"] == "boolean":
            parts = [self.solids(name, child, frame, f"{path}.children[{index}]", values, seen) for index, child in enumerate(node["children"])]
            if not parts or None in parts:
                return None
            used = parts[0] if node["operator"] == "Difference" else sum(parts, [])
            return [part | {"cut": part["cut"] or node["operator"] != "Union"} for part in used]
        sides = SIDES.get(node["kind"])
        size = {side: values.get(side, node["parameters"].get(side)) for side in sides or ()}
        if not sides or None in size.values():
            return None
        if node["kind"] == "box":
            points, radius = [[x, y, z] for x in (0, size["width"]) for y in (0, size["height"]) for z in (0, size["depth"])], [0, 0, 0]
        elif node["kind"] == "cylinder":
            points, radius = [[size["radius"], y, size["radius"]] for y in (0, size["height"])], [size["radius"] * math.sqrt(max(0, 1 - turn[i][1] ** 2)) for i in range(3)]
        else:
            points, radius = [[size["radius"]] * 3], [size["radius"]] * 3
        placed = [[shift[i] + sum(turn[i][j] * point[j] for j in range(3)) for i in range(3)] for point in points]
        span = [(min(point[i] for point in placed) - radius[i], max(point[i] for point in placed) + radius[i]) for i in range(3)]
        area = sum(size[side] > 0 for side in sides) >= 2 if node["kind"] == "box" else size["radius"] > 0
        return [{"span": span, "cut": False, "foreign": None, "area": area, "zero": [f"{path}.parameters.{side}" for side in sides if size[side] == 0], "negative": [f"{path}.parameters.{side}" for side in sides if size[side] < 0]}]

    def lengths(self, name, entry, used):
        """🔗️ The lengths in metres every product with this geometry gives the bound dimensions; nothing where one gives none, no entry without such a product."""
        definitions = {definition["id"]: definition for definition in reversed(self.catalogue["propertyDefinitions"])}
        series = {owner["id"]: owner for owner in reversed(self.catalogue["productSeries"])}
        found = []
        for product in self.catalogue["products"]:
            owner = series.get(product["seriesId"], {"geometryId": None, "sharedPropertyValues": {}})
            for variant in product["variants"] or [{"geometryId": None, "propertyValues": []}]:
                if (variant["geometryId"] or owner["geometryId"]) != name:
                    continue
                values = dict(owner["sharedPropertyValues"])
                for record in reversed(variant["propertyValues"] + product["staticProperties"]):
                    values[record["definitionId"]] = record["value"] if record["functionId"] is None else None
                lengths = {}
                for side in used:
                    value, definition = values.get(entry["parameterBindings"][side]), definitions.get(entry["parameterBindings"][side])
                    unit = value and definition and value["kind"] in ("decimal", "integer", "quantity") and (value.get("unit") or definition["unit"])
                    known = unit and unit["dimension"] == {"length": 1, "mass": 0, "time": 0, "temperature": 0} and value["value"] * unit["siFactor"] > 0
                    lengths[side] = value["value"] * unit["siFactor"] if known else None
                found.append(lengths)
        return found

    def spaces(self):
        """📦️ The overall space around the product and its envelopes (Part 2, 5.3.1), and symbols on the XY plane (Part 5, 5.3)."""
        level = ([[1, 0, 0], [0, 1, 0], [0, 0, 1]], [0, 0, 0])
        for name, entry in self.document["geometry"]["objects"].items():
            place, symbol = f"geometry.objects.{name}", entry["symbolic"]
            if symbol:
                parts = None if entry["parameterBindings"] else self.solids(name, symbol, level, f"{place}.symbolic", {}, set())
                sure = parts and not any(part["cut"] or part["foreign"] or part["negative"] for part in parts)
                flat = sure and all(abs(end) <= 1e-12 for part in parts for end in part["span"][2])
                status = "unverifiedBasis" if not sure or flat and not all(part["area"] for part in parts) else "pass" if flat else "fail"
                self.put(f"iso16757.5.geometry.symbolicPlane.{name}", (status, f"{place}.symbolic"), 0.0)
            self.bindings(name, entry, place, level)
            overall = [space["bounds"] for space in entry["spaces"] if space["kind"] == "Overall"]
            if overall:
                self.put(f"iso16757.2.5.3.1.overall.{name}", self.contained(name, entry, place, overall, level), 2.0)

    def bound(self, entry):
        entered = {side for _, part in self.primitives("", entry["shape"]) for side in part["parameters"]}
        return sorted(entered & entry["parameterBindings"].keys())

    def bindings(self, name, entry, place, level):
        """↔️ Whether every bound dimension is entered as long as each product with this geometry gives it."""
        if not entry["shape"] or not self.solids(name, entry["shape"], level, f"{place}.shape", {}, set()):
            return
        products = self.lengths(name, entry, self.bound(entry))
        parts = [part["parameters"] for _, part in self.primitives("", entry["shape"])]
        differs = [side for side in self.bound(entry) if any(values[side] is None or abs(part[side] - values[side]) > 1e-9 * values[side] for values in products for part in parts if side in part)]
        self.put(f"iso16757.2.6.2.substitute.{name}", ("unverifiedBasis", f"{place}.parameterBindings.{differs[0]}") if differs else ("info", f"{place}.parameterBindings"))

    def contained(self, name, entry, place, overall, level):
        outer, others = overall[0], [space["bounds"] for space in entry["spaces"] if space["kind"] != "Overall"]
        solid = lambda bounds: all(low < high for low, high in zip(bounds["min"], bounds["max"]))
        inside = lambda low, high, slack=0: all(outer["min"][i] - slack <= low[i] and high[i] <= outer["max"][i] + slack for i in range(3))
        if len(overall) > 1 or not solid(outer) or not all(solid(bounds) and inside(bounds["min"], bounds["max"]) for bounds in others):
            return "fail", f"{place}.spaces"
        fits = lambda parts: all(inside(*zip(*part["span"]), 1e-9) for part in parts)
        parts = entry["shape"] and self.solids(name, entry["shape"], level, f"{place}.shape", {}, set())
        if not parts:
            return "unverifiedBasis", f"{place}.shape"
        gather = lambda key: sum((part[key] for part in parts), [])
        if gather("negative"):
            return "unverifiedBasis", gather("negative")[0]
        outside = ("unverifiedBasis", f"{place}.shape") if any(part["cut"] for part in parts) else ("fail", f"{place}.spaces")
        if not fits(parts):
            return outside
        if gather("zero"):
            return "unverifiedBasis", gather("zero")[0]
        foreign = [part["foreign"] for part in parts if part["foreign"]]
        if foreign:
            return "unverifiedBasis", foreign[0]
        used = self.bound(entry)
        lengths = self.lengths(name, entry, used) if used else []
        unknown = [side for side in used if not lengths or any(values[side] is None for values in lengths)]
        if unknown:
            return "unverifiedBasis", f"{place}.parameterBindings.{unknown[0]}"
        return ("pass", f"{place}.spaces") if all(fits(self.solids(name, entry["shape"], level, "", values, set())) for values in lengths) else outside

    def part_number(self):
        rule, inputs = self.document["partNumberRule"], self.document["partNumberInputs"]
        listed = {domain["parameterId"] for product in self.catalogue["products"] for domain in product["parameterDomains"] if any(map(zero, domain["allowedValues"]))}
        if rule["kind"] == "literal":
            self.put("iso16757.5.6.10.partNumber", judge(False, ["partNumberRule"] * blank(rule["value"]), "partNumberRule"))
        if rule["kind"] == "table":
            plain = lambda value: str(value["value"]).removesuffix(".0") if value["kind"] in ("decimal", "integer", "text", "identifier", "enumeration") else None
            given = {name: plain(value) for name, value in inputs.items()}
            numbers = {row.get(rule["outputColumn"]) for row in rule["rows"] if all(given.get(name) == text for name, text in row.items() if name != rule["outputColumn"])}
            if len(numbers) != 1 or None in numbers:
                self.put("iso16757.5.6.10.partNumber", ("fail", "partNumberRule"))
        if rule["kind"] == "script" and blank(rule["source"]):
            self.put("iso16757.5.8.scriptSource", judge(False, ["partNumberRule.source"], None))
            self.put("iso16757.5.6.10.partNumber", judge(False, ["partNumberRule.source"], None))
        elif rule["kind"] == "script":
            read = sorted(set(re.findall(r"[^\W\d]\w*", rule["source"])) & inputs.keys())
            empty = [f"partNumberInputs.{name}" for name in read if missing(inputs[name])]
            doubtful = [f"partNumberInputs.{name}" for name in read if zero(inputs[name]) and name not in listed]
            result = calculated(rule["source"], inputs)
            broken = ["partNumberRule.source"] * (result is not None and result.denominator != 1)
            self.put("iso16757.5.6.10.partNumber", judge(bool(empty), broken + doubtful, "partNumberRule", "partNumberRule"))


def evaluate(document):
    return Reading(document).evaluate()


if __name__ == "__main__":
    paths = [argument for argument in sys.argv[1:] if not argument.startswith("--")]
    print(json.dumps(evaluate(json.load(open(paths[0], encoding="utf8") if paths else sys.stdin))))
