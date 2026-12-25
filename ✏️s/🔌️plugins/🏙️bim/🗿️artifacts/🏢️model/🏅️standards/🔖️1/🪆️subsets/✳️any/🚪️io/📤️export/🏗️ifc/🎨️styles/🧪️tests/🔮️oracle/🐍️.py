"""🔮️ Checks the style fixture with the standard library alone (and with ifcopenshell when installed): every appended record has the attribute count of its schema, every coloured material and every body item leads to its colour."""

import json
import pathlib
import re
import sys

ARITY = {"IFCCOLOURRGB": 4, "IFCSURFACESTYLESHADING": (1, 2), "IFCSURFACESTYLE": 3, "IFCPRESENTATIONSTYLEASSIGNMENT": 1, "IFCSTYLEDITEM": 3, "IFCSTYLEDREPRESENTATION": 4, "IFCMATERIALDEFINITIONREPRESENTATION": 4}
TOKEN = re.compile(r"\s*('(?:[^']|'')*'|#\d+|\.[A-Z0-9_]+\.|[(),$*]|-?\d+(?:\.\d*)?(?:[Ee][+-]?\d+)?|[A-Z0-9_]+)")


def arguments(text):
    stack = [[]]
    for token in TOKEN.findall(text):
        if token == "(":
            stack.append([])
        elif token == ")":
            closed = stack.pop()
            stack[-1].append(closed)
        elif token == "#" or token.startswith("#"):
            stack[-1].append(("ref", int(token[1:])))
        elif token.startswith("'"):
            stack[-1].append(token[1:-1].replace("''", "'"))
        elif token[0] in "-0123456789":
            stack[-1].append(float(token))
        elif token != ",":
            stack[-1].append(token)
    return stack[0][0]


def records(text):
    return {int(at): (name, arguments(rest)) for at, name, rest in re.findall(r"^#(\d+)=([A-Z0-9_]+)(\(.*\));$", text, re.M)}


def colour(graph, at):
    name, args = graph[at]
    if name == "IFCCOLOURRGB":
        return args[1:4]
    follow = {"IFCSTYLEDITEM": 1, "IFCPRESENTATIONSTYLEASSIGNMENT": 0, "IFCSURFACESTYLE": 2}.get(name)
    return colour(graph, args[0][1] if follow is None else args[follow][0][1])


def main():
    fixture = json.loads((pathlib.Path(__file__).parents[2] / "🧫️fixtures" / "🔣️.json").read_text("utf-8"))
    wanted = {row["material"]: row["rgb"] for row in fixture["colours"]}
    for schema, rows in fixture["appended"].items():
        graph = records(fixture["document"] + "\n" + "\n".join(rows))
        assert len(graph) == len(records(fixture["document"])) + len(rows), schema
        for row in rows:
            name, args = graph[int(row[1:row.index("=")])]
            arity = ARITY[name]
            if name == "IFCSURFACESTYLESHADING":
                arity = arity[schema == "ifc4"]
            assert len(args) == arity, (schema, row)
        materials = {args[3][1]: colour(graph, graph[args[2][0][1]][1][3][0][1]) for name, args in graph.values() if name == "IFCMATERIALDEFINITIONREPRESENTATION"}
        assert materials == wanted, (schema, materials)
        items = {args[0][1]: colour(graph, at) for at, (name, args) in graph.items() if name == "IFCSTYLEDITEM" and args[0] != "$"}
        assert items == {10: wanted[2], 20: wanted[4]}, (schema, items)
        if schema == "ifc2x3":
            assert any(name == "IFCPRESENTATIONSTYLEASSIGNMENT" for name, _ in graph.values())
    foreign = records(fixture["foreign"]["text"])
    assert colour(foreign, 2) == fixture["foreign"]["colours"]["1"]
    try:
        import ifcopenshell
    except ModuleNotFoundError:
        print("ok (standard library; ifcopenshell is not installed)")
        return
    file = ifcopenshell.file.from_string(fixture["foreign"]["text"])
    assert list(file.by_type("IfcColourRgb")[0])[1:4] == fixture["foreign"]["colours"]["1"]
    print("ok (standard library and ifcopenshell)")


if __name__ == "__main__":
    sys.exit(main())
