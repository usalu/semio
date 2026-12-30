"""Check the shared retained-role fixture using pypdf's native objects."""
import json
import sys
from itertools import combinations
from pathlib import Path
from pypdf.generic import ArrayObject, DictionaryObject, IndirectObject, NameObject, NullObject


class Graph:
    def __init__(self, objects):
        self.objects = {int(number): self.value(value) for number, value in objects.items()}

    def value(self, source):
        if source is None:
            return NullObject()
        if isinstance(source, list):
            return ArrayObject(self.value(value) for value in source)
        if "ref" in source:
            return IndirectObject(source["ref"], 0, self)
        return DictionaryObject({NameObject("/" + key): self.value(value) for key, value in source.items()})

    def get_object(self, obj):
        return self.objects.get(obj.idnum)

    def resolve(self, identity):
        owner, path = identity
        value = self.objects.get(owner)
        try:
            for part in path:
                value = value.raw_get("/" + part) if isinstance(part, str) else value[part]
        except (AttributeError, IndexError, KeyError, TypeError):
            return None
        return value

    def generators(self, identity):
        yield identity
        owner, path = identity
        if path != ("Contents",):
            return
        visited = set()
        while owner not in visited and len(visited) < 64:
            visited.add(owner)
            page = self.objects.get(owner)
            if not isinstance(page, DictionaryObject):
                return
            if "/Resources" in page:
                resources = page.raw_get("/Resources")
                if isinstance(resources, IndirectObject):
                    if isinstance(resources.get_object(), DictionaryObject) and "/Font" in resources.get_object():
                        yield (resources.idnum, ("Font",))
                elif isinstance(resources, DictionaryObject) and "/Font" in resources:
                    yield (owner, ("Resources", "Font"))
                return
            parent = page.raw_get("/Parent") if "/Parent" in page else None
            if not isinstance(parent, IndirectObject):
                return
            owner = parent.idnum

    @staticmethod
    def references(value):
        if isinstance(value, IndirectObject):
            yield (value.idnum, ())
        elif isinstance(value, (ArrayObject, DictionaryObject)):
            for child in value.values() if isinstance(value, DictionaryObject) else value:
                yield from Graph.references(child)

    def closure(self, inputs):
        open_ = [item for seed in inputs for item in self.generators(seed)]
        seen = set()
        while open_:
            item = open_.pop()
            if item not in seen:
                seen.add(item)
                open_.extend(self.references(self.resolve(item)))
        return seen


def identity(source):
    return source[0], tuple(source[1])


fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
graph = Graph(fixture["objects"])
for case in fixture["cases"]:
    target = identity(case["identity"])
    inputs = [identity(value) for value in case["dependencies"]]
    result = all(graph.resolve(value) is not None for value in [target, *inputs]) and graph.closure([target]) <= graph.closure(inputs)
    assert result == case["valid"], case["name"]
print(f"{len(fixture['cases'])} pypdf graph cases passed")

candidates = [(number, ()) for number in graph.objects]
candidates += [identity(case["identity"]) for case in fixture["cases"]]
candidates += [target for case in fixture["cases"] for target in map(identity, case["dependencies"])]
candidates = tuple(dict.fromkeys(value for value in candidates if graph.resolve(value) is not None))
laws = 0
for size in range(3):
    for inputs in combinations(candidates, size):
        covered = graph.closure(inputs)
        for target in candidates:
            assert (graph.closure([target]) <= covered) == (target in covered), (target, inputs)
            if target not in inputs and target[1]:
                inherited = {value for seed in inputs for value in graph.generators(seed) if value != seed}
                assert (target in covered) == (target in inherited), (target, inputs)
            laws += 1
print(f"{laws} pypdf generator-coverage comparisons passed")
