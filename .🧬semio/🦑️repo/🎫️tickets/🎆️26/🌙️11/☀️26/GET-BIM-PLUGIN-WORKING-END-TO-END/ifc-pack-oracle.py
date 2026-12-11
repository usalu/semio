import json, re, sys, zlib
from pathlib import Path

root = Path(sys.argv[1])
meta = json.loads((root / '🔣️.json').read_text())
packed = (root / 'catalog.ifcpack').read_bytes()
data = zlib.decompress(packed, -15)
i = 0
def take(n):
    global i
    if n < 0 or i + n > len(data): raise ValueError('truncated')
    result = data[i:i+n]; i += n; return result
def integer():
    value = 0
    for shift in range(0, 56, 7):
        byte = take(1)[0]; value |= (byte & 127) << shift
        if byte < 128: return value
    raise ValueError('integer overflow')
def opt_int(v):
    if not v: return None
    v -= 1
    return -(v+1)//2 if v % 2 else v//2
if take(5) != b'IFCP\x01': raise ValueError('bad magic')
strings = [take(integer()).decode('utf-8') for _ in range(integer())]
def string(v): return strings[v]
def opt_string(v): return None if v == 0 else string(v-1)
def optional(obj, key, value):
    if value is not None: obj[key] = value
expressions = []
for _ in range(integer()):
    tag = take(1)[0]
    if tag == 0:
        name, width, fixed = opt_string(integer()), opt_int(integer()), integer() == 1
        row = {'kind':'named','width':width,'fixed':fixed}; optional(row,'name',name)
    elif tag == 1:
        aggregate, lower, upper = opt_string(integer()), opt_int(integer()), opt_int(integer())
        lower_expr, upper_expr, flags, item = opt_string(integer()), opt_string(integer()), integer(), integer()
        row = {'kind':'aggregate','lower':lower,'upper':upper,'unique':bool(flags & 1),'optional':bool(flags & 2),'item':expressions[item]}
        optional(row,'aggregate',aggregate); optional(row,'lowerExpression',lower_expr); optional(row,'upperExpression',upper_expr)
    else: raise ValueError('unknown expression tag')
    expressions.append(row)
attributes = []
for _ in range(integer()):
    name, expr, flags, declared = integer(), integer(), integer(), integer()
    attributes.append({'name':string(name),'typeExpr':expressions[expr],'optional':bool(flags & 1),'derived':bool(flags & 2),'declaredBy':string(declared)})
def values(table): return [table[integer()] for _ in range(integer())]
schema, version, url, mirror, sha256 = [string(integer()) for _ in range(5)]
entities = {}
for _ in range(integer()):
    key, name, abstract, parent, superexpr = string(integer()), string(integer()), bool(take(1)[0]), opt_string(integer()), string(integer())
    own, all_attrs = values(attributes), values(attributes)
    derived = []
    for _ in range(integer()):
        derived.append({'name':string(integer()),'typeExpr':expressions[integer()],'redeclares':opt_string(integer()),'expression':string(integer())})
    entities[key] = {'name':name,'abstractEntity':abstract,'supertype':parent,'supertypeExpression':superexpr,'attributes':own,'allAttributes':all_attrs,'derived':derived,'inverse':values(strings),'whereRules':values(strings),'uniqueRules':values(strings)}
types = {}
for _ in range(integer()):
    key, name, kind, members, expr = string(integer()), string(integer()), string(integer()), values(strings), integer()
    row = {'name':name,'kind':kind,'members':members}
    if expr: row['typeExpr'] = expressions[expr-1]
    row['whereRules'] = values(strings); types[key] = row
def table():
    rows = {}
    for _ in range(integer()):
        key = string(integer()); rows[key] = string(integer())
    return rows
functions, rules = table(), table()
if i != len(data): raise ValueError('trailing bytes')
actual = {'schema':schema,'version':version,'source':{'url':url,'mirror':mirror,'sha256':sha256},'entities':entities,'types':types,'functions':functions,'rules':rules}
expected = {key:value for key,value in meta.items() if key != 'validation'}
assert actual == expected, 'independent IFCP decode differs from retained metadata'
shard = (root / '🧩️components/🏢️entities/00/🦀️.rs').read_text()
names = re.findall(r'entities\.insert\("([^"]+)"\.into\(\)', shard)
assert names and len(names) == len(set(names))
assert all(actual['entities'][name] == expected['entities'][name] for name in names)
print(json.dumps({'schema':schema,'shardEntries':len(names),'entities':len(entities),'types':len(types),'functions':len(functions),'rules':len(rules),'strings':len(strings),'expressions':len(expressions),'attributes':len(attributes),'packedBytes':len(packed),'payloadBytes':len(data),'shardBytes':len(shard.encode()),'metadataBytes':(root/'🔣️.json').stat().st_size},sort_keys=True))
