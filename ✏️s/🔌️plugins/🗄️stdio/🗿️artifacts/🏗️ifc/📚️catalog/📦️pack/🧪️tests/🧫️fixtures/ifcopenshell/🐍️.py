"""🐍️ Writes what IfcOpenShell knows about each schema, as the third-party reference of the committed catalogs."""
import json
import pathlib

import ifcopenshell
from ifcopenshell import ifcopenshell_wrapper as wrapper

for name, schema in (("2x3", "IFC2X3"), ("4", "IFC4"), ("4x3", "IFC4X3_ADD2")):
    entities, enumerations, selects = {}, {}, {}
    for declaration in wrapper.schema_by_name(schema).declarations():
        key = declaration.name().upper()
        entity, enumeration, select = declaration.as_entity(), declaration.as_enumeration_type(), declaration.as_select_type()
        if entity:
            entities[key] = [
                entity.supertype().name().upper() if entity.supertype() else None,
                entity.is_abstract(),
                [attribute.name() + ("?" if attribute.optional() else "") for attribute in entity.attributes()],
                [index for index, derived in enumerate(entity.derived()) if derived],
            ]
        elif enumeration:
            enumerations[key] = list(enumeration.enumeration_items())
        elif select:
            selects[key] = sorted(member.name().upper() for member in select.select_list())
    reference = {"implementation": "IfcOpenShell", "version": ifcopenshell.version, "schema": schema, "entities": entities, "enumerations": enumerations, "selects": selects}
    path = pathlib.Path(__file__).with_name(name + ".json")
    path.write_text(json.dumps(reference, sort_keys=True, separators=(",", ":")) + "\n", encoding="utf-8", newline="\n")
