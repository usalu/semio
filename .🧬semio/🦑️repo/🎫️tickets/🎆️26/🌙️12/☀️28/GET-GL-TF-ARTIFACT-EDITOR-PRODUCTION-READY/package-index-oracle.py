import json, random
from pathlib import Path
fixture = json.loads(Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/📦️package/🧵️intake/🧪️tests/index.json").read_text())
rng = random.Random(147)
keys = [s.encode() for s in fixture["keys"]] + [bytes(rng.randrange(1,256) for _ in range(rng.randrange(0,40))) for _ in range(4096)]
nodes = []
root = None
seen = {}
def bit(key, at):
    p, digit = divmod(at,9)
    return False if p >= len(key) else True if digit == 0 else bool(key[p] & (1 << (8-digit)))
for ordinal, key in enumerate(keys):
    if root is None:
        nodes.append((None, key, ordinal)); root=0; seen[key]=ordinal; continue
    cursor=root
    while nodes[cursor][0] is not None:
        node=nodes[cursor]; cursor=node[1+int(bit(key,node[0]))]
    prior=nodes[cursor][1]
    if prior == key:
        assert nodes[cursor][2] == seen[key]; continue
    common=0
    while common < min(len(prior),len(key)) and prior[common] == key[common]: common += 1
    diff=common*9 if common == min(len(prior),len(key)) else common*9+1+(8-(prior[common]^key[common]).bit_length())
    cursor=root; parent=None
    while nodes[cursor][0] is not None and nodes[cursor][0] < diff:
        side=int(bit(key,nodes[cursor][0])); parent=(cursor,side);cursor=nodes[cursor][1+side]
    leaf=len(nodes);nodes.append((None,key,ordinal));branch=len(nodes)
    sides=[cursor,cursor];sides[int(bit(key,diff))]=leaf;nodes.append((diff,*sides))
    if parent is None:root=branch
    else:
        node=list(nodes[parent[0]]);node[1+parent[1]]=branch;nodes[parent[0]]=tuple(node)
    seen[key]=ordinal
    for candidate in (key, prior):
        at=root
        while nodes[at][0] is not None:at=nodes[at][1+int(bit(candidate,nodes[at][0]))]
        assert nodes[at][1] == candidate and nodes[at][2] == seen[candidate]
assert len(nodes)==2*len(seen)-1
print("Python dict verified radix design for",len(keys),"keys and",len(seen),"distinct values")
