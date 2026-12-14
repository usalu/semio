import json

def follow(node, path):
    for ordinal in path:
        assert node["kind"] == "aggregate"
        node = node["value"][ordinal]
    return node

leaf = {"kind": "integer", "value": 7}
for depth in (1, 3, 16, 17):
    source = leaf
    for _ in range(depth):
        source = {"kind": "aggregate", "value": [source]}
    restored = json.loads(json.dumps(source))
    assert follow(restored, [0] * depth) == leaf
print("nested aggregate source paths and ordinals verified")
