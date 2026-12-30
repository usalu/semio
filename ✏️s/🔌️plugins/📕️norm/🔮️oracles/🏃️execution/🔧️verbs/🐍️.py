"""🔧️ The closed verb table: apply, refuse and invert rules for every mutation kind."""

from __future__ import annotations

# region 🔖️Imports
import copy
import functools
import importlib.util
import json
import pathlib

from semio_norm_vocabulary_document import (
    normalised,
    new_value_arguments,
    named_field,
    key_of,
    is_composed_slot,
    collection_key,
    facet_slot,
    facet_entity,
    place,
    kebab,
    qualified_field,
    selected_field,
    identified_slot,
    qualified_slot,
    indexed_collection,
    positions,
    descent,
    nested_arguments,
    nested_kind,
    plural,
    find_container,
    duplicated,
    member_slot,
    target_slot,
    derived_view,
    MISSING,
    rebuild_derived,
    Refused,
)
# endregion 🔖️Imports


# region 🔖️Declared
#: 🧭 The collection path and selectors each kind declares, keyed by kind.
DECLARED = {}

#: 🧭 The ordered alternative set-field mappings of each kind.
SETS = {}


def declare_kinds(rows):
    """🧭 Declares the kinds of one artifact from its taxonomy rows; a kind with a declared insert, remove or id-removal rule resolves its collection from the declaration, never from its name."""
    for row in rows:
        for edit in row.get("edits", []):
            if "rule" not in edit:
                raise ValueError("kind %s of %s declares an edit without a `rule`: %s" % (row.get("kind"), row.get("artifact"), sorted(edit)))
    DECLARED.clear()
    SETS.clear()
    for row in rows:
        edits = row.get("edits", [])
        fields = [edit for edit in edits if edit["rule"] == "set-field"]
        collections = [edit for edit in edits if edit["rule"] in ("insert-item", "remove-item", "id-removal")]
        if fields:
            SETS[row["kind"]] = fields
        if len(collections) > 1:
            raise ValueError("kind %s has ambiguous collection mappings" % row["kind"])
        if collections:
            DECLARED[row["kind"]] = collections[0]


#: 📚 The rolled-section catalogue by normalised designation (see `📚️catalogue`); empty until [`declare_catalogue`] ran.
CATALOGUE = {}


def declare_catalogue(sections):
    """📚 Declares the shared section catalogue: a record whose `designation` is written to a catalogued one takes the catalogue geometry with it."""
    CATALOGUE.clear()
    CATALOGUE.update(sections)


def catalogued(before, after):
    """📚 `after` with every record whose `designation` changed to a catalogued one replaced by the catalogue record (an uncatalogued designation keeps the stored geometry), like `SteelSection::from_catalogue`."""
    if isinstance(after, dict):
        out = {key: catalogued(before.get(key) if isinstance(before, dict) else None, value) for key, value in after.items()}
        designation = out.get("designation")
        known = CATALOGUE.get("".join(designation.split()).upper()) if isinstance(designation, str) else None
        old = before.get("designation") if isinstance(before, dict) else None
        return copy.deepcopy(known) if known is not None and designation != old else out
    if isinstance(after, list):
        return [catalogued(before[at] if isinstance(before, list) and at < len(before) else None, value) for at, value in enumerate(after)]
    return after


def declared_row(items, selector, arguments, kind):
    """🎯 The row one declared selector picks out of `items`: by the row id the payload key carries, by the position it carries, or the only row for an implied selector. A collection keyed by row id is addressed by id only."""
    if isinstance(items, dict) and selector["kind"] == "id":
        return items.get(arguments.get(selector["key"]))
    if not isinstance(items, list):
        raise Refused("%s addresses a list this document does not carry" % kind, "mutation.target-missing")
    if selector["kind"] == "implied":
        return items[0] if len(items) == 1 else None
    value = arguments.get(selector["key"])
    if selector["kind"] == "index":
        return items[value] if isinstance(value, int) and 0 <= value < len(items) else None
    return next((row for row in items if isinstance(row, dict) and row.get("id") == value), None)


def declared_list(document, edit, arguments, kind):
    """📚 The list a declared insert or remove path ends in: the path's `[]` segments are consumed by the selectors in order."""
    selectors, node = iter(edit["selectors"]), document
    for segment in edit["path"].split("."):
        name = segment[:-2] if segment.endswith("[]") else segment
        if not isinstance(node, dict) or name not in node:
            raise Refused("%s addresses %r, which this document does not carry" % (kind, edit["path"]), "mutation.target-missing")
        node = node[name]
        if segment.endswith("[]"):
            node = declared_row(node, next(selectors), arguments, kind)
            if node is None:
                raise Refused("%s addresses a parent row of %r this document does not hold" % (kind, edit["path"]), "mutation.target-missing")
    if not isinstance(node, list):
        raise Refused("%s addresses %r, which is not an ordered collection" % (kind, edit["path"]))
    return node


def declared_parent(document, edit, arguments):
    """📍 The record a declared set-field writes into: the path's `[]` segments are consumed by the selectors in order, the last segment is the field itself; `None` when the document does not carry the path."""
    node, selectors = document, iter(edit["selectors"])
    for segment in edit["path"].split(".")[:-1]:
        name = segment[:-2] if segment.endswith("[]") else segment
        if not isinstance(node, dict) or name not in node:
            return None
        node = node[name]
        if segment.endswith("[]"):
            selector = next(selectors, None)
            if selector is None:
                return None
            node = declared_row(node, selector, arguments, edit["path"])
    return node if isinstance(node, dict) else None


def declared_siblings(parent, edit, arguments):
    """👪 The `(argument, field)` pairs of the further `new<Field>` arguments a declared set-field kind carries: the rule names one field of its record, every other new-value argument writes the sibling field its name spells (`change-script-limits` is declared on `scriptLimits.timeoutMs` and also writes `maxSteps`); `None` when one names a field the record does not carry."""
    explicit = {item["argument"]: item["value"] for item in edit.get("arguments", []) if item["kind"] == "sibling"}
    pairs = [(argument, key_of(parent, explicit.get(argument, named_field(argument)))) for argument in new_value_arguments(arguments) if argument != edit["value"]]
    pairs.extend((argument, key_of(parent, field)) for argument, field in explicit.items() if argument in arguments and argument not in dict(pairs))
    return None if any(key is None for _, key in pairs) else pairs


def declared_choice(document, kind, arguments):
    """🎯 Selects the shortest applicable mapping; equal payload paths are alternatives, not extra writes."""
    for edit in sorted(SETS[kind], key=lambda item: item["path"].count("[]")):
        if edit["value"] not in arguments or any(item["kind"] == "text" and arguments.get(item["argument"]) != item["value"] for item in edit.get("arguments", [])):
            continue
        parent = declared_parent(document, edit, arguments)
        if parent is not None and declared_siblings(parent, edit, arguments) is not None:
            return edit, parent
    return None


def declared_get(document, kind, arguments):
    """👁️ The current value of a declared set-field."""
    edit, parent = declared_choice(document, kind, arguments)
    return parent.get(edit["path"].rpartition(".")[2])


def declared_set(document, kind, arguments):
    """✏️ A declared set-field: the declared value argument is written to the last path segment, every further new-value argument to its sibling field of the same record."""
    choice = declared_choice(document, kind, arguments)
    if choice is None:
        return None
    edit, parent = choice
    siblings = declared_siblings(parent, edit, arguments)
    field = edit["path"].rpartition(".")[2]
    if arguments[edit["value"]] is None:
        parent.pop(field, None)
    else:
        parent[field] = copy.deepcopy(arguments[edit["value"]])
    for argument, key in siblings:
        parent[key] = copy.deepcopy(arguments[argument])
    return document


def declared_restore(document, kind, arguments):
    """↩️ The arguments of the declared set-field's own inverse: the declared value and every sibling argument carrying the value the base document holds."""
    edit, parent = declared_choice(document, kind, arguments)
    restored = {**arguments, edit["value"]: copy.deepcopy(parent.get(edit["path"].rpartition(".")[2]))}
    for argument, key in declared_siblings(parent, edit, arguments):
        restored[argument] = copy.deepcopy(parent[key])
    return restored


def declared_address(edit, arguments):
    """🪪 The parent selector payload of a declared kind."""
    return {selector["key"]: arguments[selector["key"]] for selector in edit["selectors"] if selector["key"] in arguments}


def owned_rows(document, kind, edit, removed):
    """🪢 The rows other top-level lists own through the `owns` declaration of the removal (`studs` keyed by `beamId` for `beams`), as `(partner kind, list name, index, row)` in ascending index order; a list needs a declared insert kind."""
    if not isinstance(removed, dict) or "id" not in removed:
        return []
    owned = []
    for owns in edit.get("owns", []):
        rows = document.get(owns["path"])
        partner = "insert-" + owns["path"].rstrip("s")
        if not isinstance(rows, list) or partner not in DECLARED or DECLARED[partner]["rule"] != "insert-item":
            continue
        owned.extend((partner, owns["path"], at, row) for at, row in enumerate(rows) if isinstance(row, dict) and row.get(owns["key"]) == removed["id"])
    return owned


def declared_apply(document, kind, arguments):
    """⚙️ A declared insert, remove or id-removal on the list its path names."""
    edit = DECLARED[kind]
    items = declared_list(document, edit, arguments, kind)
    if edit["rule"] == "insert-item":
        element = arguments.get(edit["item"])
        if element is None:
            raise Refused("%s carries no element to insert" % kind)
        if duplicated(items, element):
            raise Refused("%s inserts id %r, which this collection already holds" % (kind, element["id"]), "mutation.duplicate-id")
        at = arguments.get(edit["index"])
        items.insert(len(items) if at is None else min(at, len(items)), copy.deepcopy(element))
    elif edit["rule"] == "remove-item":
        index = arguments.get(edit["index"])
        if not isinstance(index, int) or isinstance(index, bool) or not 0 <= index < len(items):
            raise Refused("%s addresses element %s of a collection that does not hold it" % (kind, index), "mutation.target-missing")
        removed = items.pop(index)
    else:
        position = next((at for at, row in enumerate(items) if isinstance(row, dict) and row.get("id") == arguments.get(edit["id"])), None)
        if position is None:
            raise Refused("%s addresses a row this document's %r does not hold" % (kind, edit["path"]), "mutation.target-missing")
        removed = items.pop(position)
    if edit["rule"] != "insert-item":
        for _, name, at, _row in reversed(owned_rows(document, kind, edit, removed)):
            document[name].pop(at)
    return document


def declared_partner_kind(kind, verbs):
    """🤝 The declared kind `<verb>-<noun>` paired with `kind`, over the verbs that undo it (`remove`/`retire` for an insert, `insert`/`add`/`introduce` for a removal), or `None`."""
    noun = kind.split("-", 1)[1]
    return next(("%s-%s" % (verb, noun) for verb in verbs if "%s-%s" % (verb, noun) in DECLARED), None)


def declared_inverse(document, kind, arguments):
    """↩️ The inverse of a declared insert, remove or id-removal, computed from the base document and addressed exactly as the declared partner kind declares."""
    edit = DECLARED[kind]
    items = declared_list(document, edit, arguments, kind)
    address = declared_address(edit, arguments)
    if edit["rule"] == "insert-item":
        partner = declared_partner_kind(kind, DROPS)
        element = arguments.get(edit["item"])
        if partner is None or not isinstance(element, dict):
            return []
        requested = arguments.get(edit["index"])
        at = len(items) if requested is None else min(requested, len(items))
        tail = DECLARED[partner]
        return [(partner, {**address, **({tail["index"]: at} if tail["rule"] == "remove-item" else {tail["id"]: element["id"]})})]
    partner = declared_partner_kind(kind, ADDS + ("insert",))
    if edit["rule"] == "remove-item":
        index = arguments.get(edit["index"])
        position = index if isinstance(index, int) and 0 <= index < len(items) else None
    else:
        position = next((at for at, row in enumerate(items) if isinstance(row, dict) and row.get("id") == arguments.get(edit["id"])), None)
    if partner is None or position is None:
        return []
    tail = DECLARED[partner]
    restore = [(partner, {**address, tail["index"]: position, tail["item"]: copy.deepcopy(items[position])})]
    for owned_partner, _, at, row in owned_rows(document, kind, edit, items[position]):
        restore.append((owned_partner, {DECLARED[owned_partner]["index"]: at, DECLARED[owned_partner]["item"]: copy.deepcopy(row)}))
    return restore
# endregion 🔖️Declared


# region 🔖️Verbs
#: ➕️ The verbs that bring a member into an id-keyed collection or a set-like list; `introduce` is the
#: catalogue vocabulary's spelling of `create`.
ADDS = ("create", "add", "introduce")

#: ➖️ The verbs that take one out again; `retire` is the catalogue vocabulary's spelling of `delete`.
DROPS = ("delete", "remove", "retire")


def replaces_whole(document, verb, arguments):
    """🧱 Whether a setter without a `new<Field>` argument replaces whole slots: always for `update`, whose
    arguments are facets, and for any other setter whose every argument spells a slot of the document —
    `change-materials {materials}` replaces the list."""
    return verb == "update" or (bool(arguments) and all(facet_slot(document, argument, value)[0] is not None for argument, value in arguments.items()))


#: 🫥 The nouns whose records omit a text field holding its empty value (`skip_serializing_if = "String::is_empty"`): writing `""` into such a field drops its key again.
OMITS_EMPTY = ("site",)


def reordering(kind, arguments):
    """🔀️ The `(verb, kind)` a kind is read as: `change-<noun>-order {fromIndex, toIndex}` moves a row of `<noun>s` and is read as `reorder-<noun>`."""
    positional = {normalised(name) for name in arguments} <= {"from", "to", "fromindex", "toindex"}
    if kind.startswith("change-") and kind.endswith("-order") and arguments and positional:
        return "reorder", "reorder-" + kind[len("change-"): -len("-order")]
    return kind.split("-")[0], kind


def field_name(kind, argument, document=None):
    """🎯 The field a new-value argument writes: the named field, or — for the generic `newValue` — the field the kind's noun names (`change-spacing-par {newValue}` writes `spacingPar`); the noun
    may be the head of the record's key (`change-member` writes `memberId`, `change-mass` writes `massKgPerM2`) when exactly one key starts with it."""
    name = named_field(argument)
    if normalised(name) != "value":
        return name
    noun = "-".join(kind.split("-")[1:])
    if isinstance(document, dict) and key_of(document, noun) is None:
        heads = [key for key in document if normalised(key).startswith(normalised(noun))]
        if len(heads) == 1:
            return heads[0]
        tails = [key for key in document if normalised(key).endswith(normalised(noun))]
        if not heads and len(tails) == 1:
            return tails[0]
    return noun


def optional_record(document, kind, name):
    """🫥 The record the kind's first noun locates (`site` of `change-site-en-ground-type`) when `name` is an optional field it does not carry: a record omits a field holding its empty value, so an absent key
    is that field's canonical empty state, and the field is spelled with a lower-case first letter."""
    record = document.get(key_of(document, kind.split("-")[1]) or "") if len(kind.split("-")) > 2 else None
    return (record, name[:1].lower() + name[1:]) if isinstance(record, dict) and key_of(record, name) is None else (None, None)


def keyed_row(document, kind, arguments):
    """🗝️ The `(rows, key, old, argument)` of a keyed upsert `change-<member> {key, value}` (the value argument may also spell `newValue`) inside the record an address descended into (`change-case-number {caseId, key, value}`
    writes the `numbers` row `key` of the case `caseId`, which the descent has already selected). A member that is a map takes any one address argument for its key and any one new-value argument for the entry
    (`change-part-number-input {key, newValue}`, `change-edition-profile {sheet, newChoice}`); `None` when the kind is not of that shape. `rows` is a list of `{id, value}` rows or a map, `old` the value it holds under
    the key (`None` when absent), and a `null` value removes the entry."""
    segments = kind.split("-")[1:]
    if kind.split("-")[0] != "change" or not segments or len(arguments) != 2 or not isinstance(document, dict):
        return None
    noun = "-".join(segments)
    member = key_of(document, plural(noun)) or (key_of(document, noun) if len(segments) > 1 else None)
    updates = [name for name in arguments if normalised(name) == "value" or name in new_value_arguments(arguments)]
    addresses = [name for name in arguments if name not in updates]
    if len(updates) != 1 or len(addresses) != 1:
        return None
    argument, address = updates[0], addresses[0]
    if member is not None and isinstance(document[member], dict):
        return document[member], arguments[address], document[member].get(arguments[address]), argument
    if address != "key" or normalised(argument) not in ("value", "newvalue"):
        return None
    if member is None or not isinstance(document[member], list):
        if len(segments) == 1:
            raise Refused("%s addresses a member list this document does not carry" % kind)
        return None
    rows = document[member]
    return rows, arguments["key"], next((row["value"] for row in rows if row.get("id") == arguments["key"]), None), argument


#: 🔁 The per-subset settlers: functions `(base, after) -> after` that bring state a subset's format derives from the mutated fields (a native record mirroring typed attributes) in line, once the generic mutation has been applied.
SETTLERS = []


def declare_settlers(settlers):
    """🔁 Declares the subset's settlers; they run in order on every applied mutation."""
    SETTLERS.clear()
    SETTLERS.extend(settlers)


def apply_mutation(base, kind, arguments, view=MISSING):
    """⚙️ Applies one typed mutation and returns the resulting document, raising [`Refused`] when the
    verb's addressing law cannot be satisfied — an out-of-range index, a field the document has no key
    for, or a composed child slot whose new identity is not derivable from the document alone. Any
    derived mirror the document keeps is rebuilt on the way out, never left stale."""
    mutated = rebuild_derived(derived_view(base) if view is MISSING else view, catalogued(base, apply_verb(copy.deepcopy(base), kind, arguments)) if CATALOGUE else apply_verb(copy.deepcopy(base), kind, arguments), base)
    for settle in SETTLERS:
        mutated = settle(base, mutated)
    dropped = dropped_zeros(base, mutated) if kind not in STATED_ZERO_KINDS else []
    return with_statements(mutated, [statement for statement in mutated["statedZeros"] if statement not in dropped]) if dropped else mutated


#: 0️⃣ The kinds that state an entry's 0 as meant, and withdraw the statement again.
STATED_ZERO_KINDS = ("change-stated-zero", "remove-stated-zero")


@functools.lru_cache(maxsize=None)
def stated_zeros():
    """0️⃣ The independent reference of the stated zeros (`⚖️compliance/0️⃣️stated-zeros/🐍️.py`)."""
    spec = importlib.util.spec_from_file_location("semio_norm_stated_zeros", pathlib.Path(__file__).resolve().parents[3] / "⚖️compliance" / "0️⃣️stated-zeros" / "🐍️.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def with_statements(document, statements):
    """📃 `document` holding `statements`; an empty list has no key."""
    document.pop("statedZeros", None)
    return {**document, "statedZeros": statements} if statements else document


def apply_stated_zero(document, kind, arguments):
    """✍️ States or withdraws one 0; a path without a statement has nothing to withdraw."""
    held, path = document.get("statedZeros", []), arguments["path"]
    if kind == "remove-stated-zero":
        if all(statement["path"] != path for statement in held):
            raise Refused("%s addresses %r, whose 0 is not stated" % (kind, path), "mutation.target-missing")
        rows = {"stated": [], "withdrawn": [path]}
    else:
        rows = {"stated": [{"path": path, "reason": arguments["newReason"]}], "withdrawn": []}
    return with_statements(document, stated_zeros().applied(rows, held))


def dropped_zeros(base, after):
    """🔗️ The statements of `base` whose own entry an edit to `after` changes or removes."""
    held = base.get("statedZeros", [])
    kept = stated_zeros().followed(held, base, after) if held else []
    return [statement for statement in held if statement not in kept]


def type5_target(document, arguments):
    """🖼️ Selects the owned product or its explicitly identified variant."""
    product = next((p for p in document.get("catalogue", {}).get("products", []) if p.get("id") == arguments.get("productId")), None)
    if product is None:
        return None
    variant = arguments.get("variantId")
    return product if variant is None else next((v for v in product.get("variants", []) if v.get("id") == variant), None)


def apply_type5(document, arguments):
    """🧾️ Enforces the same evidence references and provenance as the typed mutation."""
    import datetime
    import re
    target = type5_target(document, arguments)
    if target is None:
        raise Refused("Product or variant does not exist", "mutation.target-missing")
    evidence = arguments.get("newEvidence")
    if evidence is not None:
        if evidence.get("geometryId") not in document.get("geometry", {}).get("objects", {}):
            raise Refused("Geometry does not exist", "mutation.invalid-reference")
        recognition = evidence.get("recognition")
        if recognition is not None:
            date = recognition.get("assessedAt", "")
            match = re.fullmatch(r"([0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2})(?:\.[0-9]+)?Z", date)
            try:
                valid_date = bool(match) and datetime.datetime.strptime(match.group(1), "%Y-%m-%dT%H:%M:%S") is not None
            except ValueError:
                valid_date = False
            classes = document.get("catalogue", {}).get("productClasses", [])
            if not any(c.get("id") == recognition.get("assessedClassId") for c in classes) or not recognition.get("assessedGeometryFingerprint", "").strip() or not recognition.get("assessor", "").strip() or not valid_date:
                raise Refused("Recognition class and provenance must be valid", "mutation.invalid-evidence")
    target["type5"] = copy.deepcopy(evidence)
    return document


def apply_verb(document, kind, arguments):
    """⚙️ The verb itself, on a document this call owns — inside the record a nested addressing selects."""
    if kind == "set-product-type5-evidence":
        return apply_type5(document, arguments)
    if kind in STATED_ZERO_KINDS:
        return apply_stated_zero(document, kind, arguments)
    if kind in DECLARED:
        return declared_apply(document, kind, arguments)
    if kind in SETS and declared_set(document, kind, arguments) is not None:
        return document
    steps, record = descent(document, kind, arguments)
    if record is not None:
        apply_verb(record, nested_kind(kind, steps), nested_arguments(arguments, steps))
        return document
    if any(isinstance(value, int) for _, value in steps):
        raise Refused("%s addresses a nested record %s that this document does not hold" % (kind, json.dumps(dict(steps))))
    verb, kind = reordering(kind, arguments)
    updates = new_value_arguments(arguments)
    address = {key: value for key, value in arguments.items() if key not in updates}

    keyed = keyed_row(document, kind, arguments)
    if keyed is not None:
        rows, row_key, old, argument = keyed
        value = arguments[argument]
        if isinstance(rows, dict):
            if value is None:
                rows.pop(row_key, None)
            else:
                rows[row_key] = copy.deepcopy(value)
            return document
        row = next((row for row in rows if row.get("id") == row_key), None)
        if row is not None and value is None:
            rows.remove(row)
        elif row is not None:
            row["value"] = copy.deepcopy(value)
        elif value is not None:
            rows.append({"id": row_key, "value": copy.deepcopy(value)})
        return document

    if verb in ("change", "set", "specify", "update", "rename", "edit", "replace", "resize"):
        if not updates and replaces_whole(document, verb, arguments):
            for argument, value in arguments.items():
                owner, slot = facet_slot(document, argument, value)
                if owner is None:
                    raise Refused("%s replaces the facet %r, which this document neither holds as a field nor as an identified member" % (kind, argument))
                place(owner, slot, value)
            return document
        if not updates:
            raise Refused("%s carries no new-value argument" % kind)
        if "index" in address:
            items = indexed_collection(document, kind, [field_name(kind, argument, document) for argument in updates])
            index = address["index"]
            if not isinstance(items, list) or not isinstance(index, int) or index >= len(items):
                raise Refused("%s addresses element %s of a collection that does not hold it" % (kind, index))
            for argument in updates:
                owner, key = qualified_field(items[index], kind, field_name(kind, argument, document))
                if owner is None:
                    raise Refused("%s names element field %r, which this document has no key for" % (kind, field_name(kind, argument, document)))
                owner[key] = copy.deepcopy(arguments[argument])
            return document
        selected = selected_field(document, kind, address) if len(updates) == 1 else None
        if selected is not None:
            document[selected] = copy.deepcopy(arguments[updates[0]])
            return document
        for argument in updates:
            owner, slot = identified_slot(document, kind, address.get("id"), field_name(kind, argument, document))
            if owner is not None:
                owner[slot] = copy.deepcopy(arguments[argument])
                continue
            key = key_of(document, field_name(kind, argument, document))
            if key is None:
                owner, slot = target_slot(document, kind, address, field_name(kind, argument, document), arguments[argument])
                if owner is None:
                    owner, slot = identified_slot(document, kind, address.get("id"), field_name(kind, argument, document))
                if owner is None:
                    owner, slot = qualified_slot(document, kind, field_name(kind, argument, document), arguments[argument])
                if owner is None:
                    record, spelled = optional_record(document, kind, field_name(kind, argument, document))
                    if record is None:
                        raise Refused("%s names %r, which this document has no key for at its root or under the owner the kind's noun locates" % (kind, field_name(kind, argument, document)))
                    if arguments[argument] not in ("", None):
                        record[spelled] = copy.deepcopy(arguments[argument])
                    continue
                owner[slot] = copy.deepcopy(arguments[argument])
                if arguments[argument] == "" and isinstance(owner, dict) and kind.split("-")[1] in OMITS_EMPTY:
                    owner.pop(slot)
                continue
            if is_composed_slot(document[key]) and not is_composed_slot(arguments[argument]):
                raise Refused("%s would write content into the composed child slot %r, whose childId is content-addressed by a function no specification in this repository states" % (kind, key))
            document[key] = copy.deepcopy(arguments[argument])
        return document

    if verb == "clear":
        key = key_of(document, "-".join(kind.split("-")[1:]))
        if key is None:
            raise Refused("%s names a field this document has no key for" % kind)
        document[key] = None
        return document

    if verb == "insert":
        key = collection_key(document, kind)
        items = document.get(key or "")
        if is_composed_slot(items):
            raise Refused("%s would seed the composed child slot %r, whose childId is content-addressed by a function no specification in this repository states" % (kind, key))
        if not isinstance(items, list):
            raise Refused("%s addresses %r, which is not an ordered collection" % (kind, key))
        element = next((value for name, value in arguments.items() if name != "index" and isinstance(value, (dict, list))), None)
        if element is None:
            element = next((value for name, value in arguments.items() if name != "index"), None)
        if element is None:
            raise Refused("%s carries no element to insert" % kind)
        if duplicated(items, element):
            raise Refused("%s inserts id %r, which this collection already holds" % (kind, element["id"]), "mutation.duplicate-id")
        items.insert(min(arguments.get("index", len(items)), len(items)), copy.deepcopy(element))
        return document

    if verb == "remove":
        key = collection_key(document, kind)
        items = document.get(key or "")
        if is_composed_slot(items):
            raise Refused("%s addresses the composed child slot %r, whose contents this document does not carry" % (kind, key))
        index = arguments.get("index")
        if isinstance(items, list) and isinstance(index, int) and index < len(items) and len(arguments) == 1:
            items.pop(index)
            return document
        return collection_verb(document, kind, arguments)

    if verb == "reorder":
        key = collection_key(document, kind)
        items = document.get(key or "")
        if is_composed_slot(items):
            raise Refused("%s addresses the composed child slot %r, whose contents this document does not carry" % (kind, key))
        source, target = (arguments.get(name) for name in positions(arguments))
        if not isinstance(items, list) or not isinstance(source, int) or not isinstance(target, int) or source >= len(items) or target >= len(items):
            raise Refused("%s addresses positions %s→%s of a collection that does not hold them" % (kind, source, target))
        items.insert(target, items.pop(source))
        return document

    if verb in ADDS + DROPS:
        return collection_verb(document, kind, arguments)

    raise AssertionError("%s: this implementation does not implement the verb this kind declares" % kind)


def owned_collection(document, kind, arguments):
    """📦 The `(collection, element_argument)` a rule-2 or rule-4 verb addresses: the collection the
    kind's noun names outright, or — when the noun is `<owner>-<member>` — the member collection inside
    the owner the address selects."""
    segments = kind.split("-")[1:]
    noun = "-".join(segments)
    parent, key = find_container(document, plural(noun))
    if parent is None:
        parent, key = find_container(document, noun)
    if parent is not None:
        return parent[key], noun
    for cut in range(len(segments) - 1, 0, -1):
        head = "-".join(segments[:cut])
        for spelled in (plural(head), head):
            parent, key = find_container(document, spelled)
            if parent is not None and isinstance(parent[key], list) and parent[key] and all(isinstance(row, dict) and "id" in row for row in parent[key]) and cut > 1:
                return parent[key], noun
    for cut in range(1, len(segments)):
        parent, key = find_container(document, plural("-".join(segments[cut:])))
        if parent is not None and isinstance(parent[key], list):
            return parent[key], noun
    for cut in range(len(segments) - 1, 0, -1):
        owner_name, member_name = "-".join(segments[:cut]), "-".join(segments[cut:])
        parent, key = find_container(document, plural(owner_name))
        if parent is None:
            parent, key = find_container(document, owner_name)
        if parent is None:
            continue
        owner = parent[key]
        address = {name: value for name, value in arguments.items() if name in ("id", "key", "sheet") or normalised(name).endswith("id")}
        if not isinstance(owner, list) and not (isinstance(owner, dict) and key_of(owner, plural(member_name)) is None and key_of(owner, member_name) is None):
            pass
        if isinstance(owner, dict) and (key_of(owner, plural(member_name)) or key_of(owner, member_name)):
            inner = key_of(owner, plural(member_name)) or key_of(owner, member_name)
            return owner[inner], member_name
        container, member_key = member_slot(owner, address)
        if container is None:
            continue
        member = container[member_key]
        inner = key_of(member, plural(member_name)) or key_of(member, member_name) if isinstance(member, dict) else None
        if inner is not None:
            return member[inner], member_name
    return None, None


def collection_verb(document, kind, arguments):
    """➕➖ `create`/`delete` on an id-keyed collection and `add`/`remove` on a set-like member list —
    derivation rule 2's and rule 4's verbs, addressed by the format's own native key."""
    verb = kind.split("-")[0]
    collection, noun = owned_collection(document, kind, arguments)
    if collection is None:
        raise Refused("%s addresses a collection this document does not carry" % kind)
    if verb in ADDS:
        element = next((value for name, value in arguments.items() if normalised(name) == normalised(noun)), None)
        if element is None:
            element = next((value for name, value in arguments.items() if isinstance(value, (dict, list))), None)
        if element is None:
            raise Refused("%s carries no element to add" % kind)
        if duplicated(collection, element):
            raise Refused("%s adds id %r, which this collection already holds" % (kind, element["id"]), "mutation.duplicate-id")
        if isinstance(collection, list):
            index = arguments.get("index")
            collection.insert(min(index, len(collection)) if isinstance(index, int) else len(collection), copy.deepcopy(element))
        elif isinstance(collection, dict):
            identity = element.get("id") if isinstance(element, dict) else None
            if identity is None:
                raise Refused("%s adds to a keyed collection but its element carries no id" % kind)
            collection[identity] = copy.deepcopy(element)
        else:
            raise Refused("%s addresses %r, which is not a collection" % (kind, noun))
        return document
    address = {name: value for name, value in arguments.items() if name != "index" or isinstance(collection, list)}
    container, member_key = member_slot(collection, address)
    if container is None:
        raise Refused("%s addresses a member this document's %r does not hold" % (kind, noun), "mutation.target-missing")
    if isinstance(container, dict):
        del container[member_key]
    else:
        container.pop(member_key)
    return document


def inverse_mutation(kinds, document, kind, arguments):
    """↩️ [`inverse_verb`], followed by one `change-stated-zero` for every statement the mutation takes away or replaces."""
    held = document.get("statedZeros", []) if isinstance(document, dict) else []
    if kind in STATED_ZERO_KINDS:
        before = [statement for statement in held if statement["path"] == arguments["path"]]
        return [("change-stated-zero", {"path": row["path"], "newReason": row["reason"]}) for row in before] or ([("remove-stated-zero", {"path": arguments["path"]})] if kind == "change-stated-zero" else [])
    steps = inverse_verb(kinds, document, kind, arguments)
    if not held:
        return steps
    try:
        dropped = dropped_zeros(document, apply_mutation(document, kind, arguments))
    except Refused:
        return steps
    return steps + [("change-stated-zero", {"path": row["path"], "newReason": row["reason"]}) for row in dropped]


def inverse_verb(kinds, document, kind, arguments):
    """↩️ The mutation's own inverse, always computed from the BASE document, and empty when the target
    is missing — both stated by the addressing convention. A nested kind inverts inside the record its
    addressing selects and every inverse step keeps that same addressing."""
    if kind == "set-product-type5-evidence":
        target = type5_target(document, arguments)
        return [] if target is None else [(kind, {**arguments, "newEvidence": copy.deepcopy(target.get("type5"))})]
    if kind in DECLARED:
        return declared_inverse(document, kind, arguments)
    if kind in SETS:
        for edit in SETS[kind]:
            if edit["value"] != "":
                continue
            parent = declared_parent(document, edit, arguments)
            old = None if parent is None else parent.get(edit["path"].rpartition(".")[2])
            if old is None:
                return []
            for partner in kinds:
                for candidate in SETS.get(partner, []):
                    if candidate["path"] == edit["path"] and candidate["value"]:
                        return [(partner, {**arguments, candidate["value"]: copy.deepcopy(old)})]
    if kind in SETS and declared_set(copy.deepcopy(document), kind, arguments) is not None:
        inverse = declared_restore(document, kind, arguments)
        edit, _ = declared_choice(document, kind, arguments)
        if inverse[edit["value"]] is None:
            for partner in kinds:
                if any(candidate["path"] == edit["path"] and candidate["value"] == "" for candidate in SETS.get(partner, [])):
                    return [(partner, {key: value for key, value in arguments.items() if key != edit["value"]})]
        keys = [selector["key"] for selector in edit["selectors"] if selector["kind"] == "id" and selector["key"] in arguments]
        if edit["path"].rpartition(".")[2] == "id" and keys and edit["value"] in arguments:
            inverse[keys[-1]] = arguments[edit["value"]]
        return [(kind, inverse)]
    steps, record = descent(document, kind, arguments)
    if record is not None:
        inner = nested_kind(kind, steps)
        prefix = kind.split("-", 1)[1][: len(kind.split("-", 1)[1]) - len(inner.split("-", 1)[1])]
        outer = lambda step: next((candidate for candidate in (step.replace("-", "-" + prefix, 1), step) if candidate in kinds), step)
        left = nested_arguments(arguments, steps)
        renamed = next((left[key] for key in new_value_arguments(left) if normalised(named_field(key)) == "id"), None)
        address = {**dict(steps), steps[-1][0]: renamed} if renamed is not None and steps and isinstance(steps[-1][1], str) else dict(steps)
        return [(outer(step), {**address, **payload}) for step, payload in inverse_mutation([nested_kind(candidate, steps) for candidate in kinds], record, inner, left)]
    if any(isinstance(value, int) for _, value in steps):
        return []
    original = kind
    verb, kind = reordering(kind, arguments)
    updates = new_value_arguments(arguments)
    address = {key: value for key, value in arguments.items() if key not in updates}
    noun = "-".join(kind.split("-")[1:])

    keyed = keyed_row(document, kind, arguments)
    if keyed is not None:
        rows, row_key, old, argument = keyed
        if old is None and arguments[argument] is None:
            return []
        return [(kind, {**arguments, argument: copy.deepcopy(old)})]

    if verb in ("change", "set", "specify", "update", "rename", "edit", "replace", "resize"):
        if not updates and replaces_whole(document, verb, arguments):
            restored, drops = {}, []
            for argument, value in arguments.items():
                owner, slot = facet_slot(document, argument, value)
                if owner is None:
                    return []
                if isinstance(owner, list) and slot == len(owner):
                    partner = declared_partner(kinds, DROPS, kebab(facet_entity(argument)))
                    if partner is None:
                        return []
                    drops.append((partner, {"index": slot} if partner.startswith("remove-") else {"id": value["id"]}))
                    continue
                restored[argument] = copy.deepcopy(owner[slot])
            return ([(kind, restored)] if restored else []) + drops
        source = document
        if "index" in address:
            items = indexed_collection(document, kind, [field_name(kind, argument, document) for argument in updates])
            index = address["index"]
            if not isinstance(items, list) or not isinstance(index, int) or index >= len(items):
                return []
            restored = dict(address)
            for argument in updates:
                owner, key = qualified_field(items[index], kind, field_name(kind, argument, document))
                if owner is None:
                    return []
                restored[argument] = copy.deepcopy(owner[key])
            return [(kind, restored)]
        restored = dict(address)
        selected = selected_field(source, kind, address) if len(updates) == 1 else None
        if selected is not None:
            return [(kind, {**restored, updates[0]: copy.deepcopy(source[selected])})]
        for argument in updates:
            owner, slot = identified_slot(document, kind, address.get("id"), field_name(kind, argument, document))
            if owner is not None:
                restored[argument] = copy.deepcopy(owner[slot])
                continue
            key = key_of(source, field_name(kind, argument, document))
            if key is not None:
                restored[argument] = copy.deepcopy(source[key])
                continue
            owner, slot = target_slot(document, kind, address, field_name(kind, argument, document), arguments[argument])
            if owner is None:
                owner, slot = identified_slot(document, kind, address.get("id"), field_name(kind, argument, document))
            if owner is None:
                owner, slot = qualified_slot(document, kind, field_name(kind, argument, document), arguments[argument])
            if owner is None:
                record, _ = optional_record(document, kind, field_name(kind, argument, document))
                if record is None:
                    return []
                restored[argument] = type(arguments[argument])() if isinstance(arguments[argument], str) else None
                continue
            restored[argument] = copy.deepcopy(owner[slot])
        return [(kind, restored)]

    if verb == "clear":
        key = key_of(document, noun)
        partner = declared_partner(kinds, ("change", "set"), noun)
        if key is None or document[key] is None or partner is None:
            return []
        return [(partner, {"new" + "".join(part.capitalize() for part in noun.split("-")): copy.deepcopy(document[key])})]

    if verb == "insert":
        items = document.get(collection_key(document, kind) or "")
        if not isinstance(items, list):
            return []
        return [("remove-" + noun, {"index": min(arguments.get("index", len(items)), len(items))})]

    if verb == "remove" and ("insert-" + noun) in kinds and "index" in arguments:
        items = document.get(collection_key(document, kind) or "")
        index = arguments.get("index")
        if not isinstance(items, list) or not isinstance(index, int) or index >= len(items):
            return []
        return [("insert-" + noun, {"index": index, noun: copy.deepcopy(items[index])})]

    if verb == "reorder":
        items = document.get(collection_key(document, kind) or "")
        source_name, target_name = positions(arguments)
        source, target = arguments.get(source_name), arguments.get(target_name)
        if not isinstance(items, list) or not isinstance(source, int) or not isinstance(target, int) or source >= len(items) or target >= len(items):
            return []
        return [(original, {source_name: min(target, len(items) - 1), target_name: source})]

    if verb in ADDS:
        collection, member = owned_collection(document, kind, arguments)
        partner = declared_partner(kinds, ("delete", "remove", "insert", "retire"), noun)
        if partner is None or collection is None:
            return []
        carrier = next((name for name in arguments if normalised(name) in (normalised(member), normalised(noun))), None)
        element = arguments.get(carrier)
        return [(partner, undo_address(collection, element, {name: value for name, value in arguments.items() if name != carrier}, member))]

    if verb in DROPS:
        collection, member = owned_collection(document, kind, arguments)
        if collection is None:
            return []
        container, member_key = member_slot(collection, {name: value for name, value in arguments.items() if name != "index" or isinstance(collection, list)})
        if container is None:
            return []
        captured = copy.deepcopy(container[member_key])
        owner_address = {name: value for name, value in arguments.items() if name not in ("index", "id") and normalised(name) != normalised(member) and not normalised(name).endswith(normalised(member) + "id")}
        partner = declared_partner(kinds, ("create", "add", "insert", "introduce"), noun)
        if partner is not None:
            payload = dict(owner_address)
            payload[member] = captured
            if isinstance(container, list):
                payload["index"] = member_key
            return [(partner, payload)]
        setter = declared_partner(kinds, ("change", "set", "replace"), noun)
        if setter is None:
            return []
        return [(setter, dict(arguments, **{"new_value": captured}))]

    return []


def declared_partner(kinds, verbs, noun):
    """🤝 The inverse partner the verb table names, restricted to the kinds this vocabulary actually
    declares — "a real inverse partner verb in the SAME dispatch enum"."""
    return next(("%s-%s" % (verb, noun) for verb in verbs if "%s-%s" % (verb, noun) in kinds), None)


def undo_address(collection, element, arguments, noun):
    """🪪 The address that undoes a `create`/`add`: the element's own native key where it has one, its
    landing position where the collection is an anonymous ordered list, and the forward address of the
    owner it was added to in either case."""
    address = {name: value for name, value in arguments.items() if normalised(name) != normalised(noun) and name != "index"}
    identity = element.get("id") if isinstance(element, dict) else None
    if identity is None and isinstance(element, dict) and isinstance(element.get("identity"), dict):
        identity = next((value for key, value in element["identity"].items() if "article" in key or key == "id"), None)
    if identity is not None:
        address["%s_id" % noun.replace("-", "_") if address else "id"] = identity
        return address
    if isinstance(collection, list):
        address["index"] = len(collection) if arguments.get("index") is None else min(arguments["index"], len(collection))
    return address
# endregion 🔖️Verbs
