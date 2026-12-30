from decimal import Decimal, InvalidOperation
from pathlib import Path
import json
import re
import sys

from lxml import etree

namespace = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
cases = json.loads(Path(sys.argv[1]).read_text())

def xml_element(element):
    scope = {
        "local": (namespace, "local:"),
        "foreign": ("urn:fixture:foreign", ""),
    }.get(element.get("namespace"))
    prefix = scope[1] if scope else ""
    bindings = f' xmlns{":" + prefix[:-1] if prefix else ""}="{scope[0]}"' if scope else ""
    name = prefix + element["name"]
    body = []
    for index, part in enumerate(element["text"]):
        if element.get("cdata") and index > 0:
            body.append(f"<![CDATA[{part}]]>")
        else:
            wrapper = etree.Element("part")
            wrapper.text = part
            encoded = etree.tostring(wrapper, encoding="unicode")
            body.append(encoded[6:-7] if part else "")
    return f"<{name}{bindings}>{''.join(body)}</{name}>"

def project_text(value, kind):
    if kind == "s":
        index = int(value)
        if not 0 <= index < 2:
            raise ValueError(f"cell in worksheet: shared-string index {index} out of range (2 entries)")
        return ["shared", index]
    if kind == "b":
        return ["boolean", (value or "").strip().lower() in {"1", "true"}]
    if kind == "e":
        return ["error", value or ""]
    if kind == "str":
        decoded = re.sub(r"_x([0-9A-Fa-f]{4})_", lambda match: chr(int(match.group(1), 16)), value or "")
        return ["text", decoded]
    if kind is not None and kind != "n":
        return ["text", value or ""]
    if value in ("", None):
        return ["empty"]
    try:
        return ["number", float(Decimal(value.strip()))]
    except InvalidOperation as error:
        raise ValueError(f"cell in worksheet: invalid numeric value {json.dumps(value)}") from error

for case in cases:
    children = "".join(xml_element(element) for element in case["elements"])
    cell = etree.fromstring(f'<c xmlns="{namespace}">{children}</c>')
    formula = cell.find(f"{{{namespace}}}f")
    cache = cell.find(f"{{{namespace}}}v")
    text = None if cache is None else "".join(cache.itertext())
    kind = case.get("type")
    try:
        if formula is None:
            value = project_text(text, kind)
        else:
            result = None if text is None or text == "" and kind != "str" else project_text(text, kind)
            value = ["formula", "".join(formula.itertext()), result]
    except ValueError as error:
        assert str(error) == case["error"], case["name"]
    else:
        assert value == case["expected"], case["name"]
print(f"{len(cases)} independent lxml and Decimal worksheet value cases passed")
