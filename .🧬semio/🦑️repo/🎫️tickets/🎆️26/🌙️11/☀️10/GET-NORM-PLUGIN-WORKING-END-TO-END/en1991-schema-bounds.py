"""📏️ Puts the lower bounds of EN 1991 into the snapshot, artifact and mutation schemas below <subset root>, corrects the codec seed rows that carry an impossible sign and prints the Rust list of bounds. Usage: python3 en1991-schema-bounds.py <subset root> [--rust <file>]"""
import json, pathlib, re, sys

ABOVE = {
    'FloorArea': 'area', 'SelfWeightElement': 'thickness', 'RoofArea': 'cE cT', 'WindFace': 'cS cD',
    'AccidentalImpact': 'vehicleMass vehicleSpeed', 'AccidentalExplosion': 'explosionMass standoff', 'BridgeLane': 'width',
    'ConstructionStage': 'durationDays returnYears', 'RoofSurface': 'extent', 'WindBridge': 'deckWidth deckDepth heightAboveGround span',
    'DynamicElement': 'height width logDecrement massPerLength strouhal', 'ImpactAction': 'mass', 'InternalExplosion': 'volume ventArea',
    'ThermalSection': 'length depth alphaMicro', 'HelicopterLanding': 'mass', 'TieRun': 'spacing span', 'ConstructionLoad': 'magnitude',
    'FallingLoad': 'mass stoppingDistance', 'ExecutionImperfection': 'height tolerance verticalLoad', 'CraneHoist': 'ratedLoad',
    'Footbridge': 'loadedLength deckWidth naturalFrequency', 'RailDynamic': 'determinantLength', 'LoadDispersal': 'wheelLength wheelWidth',
    'BulkSolid': 'internalFriction', 'RotatingMachine': 'mass frequency', 'LocalFire': 'fireDiameter heatReleaseRate', 'SnowGuard': 'slopeLength',
    'RailDerailment': 'assumedLineLoad loadedLength', 'DerailmentCase': 'designForceX', 'SupportCollision': 'height', 'DustExplosion': 'kst pMax volume ventArea staticOpeningPressure designPressure',
    '': 'enSk enVb airDensity height width depth fireDuration fireCompartmentArea fireCompartmentHeight fireThermalInertia bridgeSpan bridgeLaneWidth hoistingSpeed siloBulkDensity siloHeight siloHydraulicRadius siloMu siloK railAlpha craneRunwayLength craneWheelBase siloDiameter',
}
FREE = {
    'WindFace': 'cPe10 cPe1 cPi assumedWp', 'BridgeLane': 'offset', 'Placement': 'x y z yaw', 'SpecialVehicle': 'x y', 'ImpactAction': 'x y', 'CaseNumber': 'value',
    'HelicopterLanding': 'x y', 'TieRun': 'x y', 'FallingLoad': 'x y', 'ExecutionImperfection': 'x y', 'DerailmentCase': 'x y', 'SupportCollision': 'positionX',
    '': 'altitude tMax tMin t0 bridgeTandemX craneX',
}
SEED = {'floors': 'area assumedQk assumedQkConcentrated assumedPartitions', 'selfWeightElements': 'thickness assumedGk', 'roofs': 'cE parapetHeight driftObstructionHeight assumedSk', 'windFaces': 'z loadedArea'}
ROOT = pathlib.Path(sys.argv[1])
snake = lambda s: re.sub(r'([A-Z])', lambda m: '_' + m[1].lower(), s)
split = lambda table, own: set(table.get(own, '').split())


def rule(own, field):
    return None if field in split(FREE, own) else 'exclusiveMinimum' if field in split(ABOVE, own) else 'minimum'


LAYOUTS = [lambda d: json.dumps(d, ensure_ascii=False, indent=2), lambda d: json.dumps(d, ensure_ascii=False, separators=(',', ':')), lambda d: json.dumps(d, ensure_ascii=False)]


def layout(before):
    """🧾️ The writer that reproduces the file exactly as it is, so a change shows only the changed values."""
    return next((w for w in LAYOUTS if w(json.loads(before)) == before.rstrip('\n')), None)


def save(path, before, data):
    write = layout(before)
    assert write, f'{path}: unknown layout'
    path.write_text(write(data) + before[len(before.rstrip('\n')):])


def bound_schema(path):
    """📌️ Inserts each bound after the type of its field, on the line that holds the definition; every other byte stays."""
    text = path.read_text()
    data = json.loads(text)
    rows = text.split('\n')
    count, seen = {}, {}
    for own, body in [('', data)] + list(data['$defs'].items()):
        at = [i for i, row in enumerate(rows) if row.startswith(f'    "{own}":{{' if own else '  "properties":{')]
        assert len(at) == 1, (own, at)
        for field, spec in (body.get('properties') or {}).items():
            if spec.get('type') != 'number':
                continue
            seen.setdefault(own, set()).add(field)
            key = rule(own, field)
            if key:
                count[(own, field)] = key
                if key in spec:
                    continue
                here = f'"{field}":{{"type":"number"'
                assert rows[at[0]].count(here) == 1, (own, field, rows[at[0]].count(here))
                rows[at[0]] = rows[at[0]].replace(here, f'{here},"{key}":0')
    for table in (ABOVE, FREE):
        for own in table:
            assert split(table, own) <= seen[own], (own, split(table, own) - seen[own])
    text = '\n'.join(rows)
    after = json.loads(text)
    for (own, field), key in count.items():
        assert (after['$defs'][own] if own else after)['properties'][field][key] == 0, (own, field)
    path.write_text(text)
    return count, after


count, snapshot = bound_schema(ROOT / '🧬️schema/📸️snapshot/🔣️.json')
artifact, _ = bound_schema(ROOT / '🧬️schema/🔣️.json')
assert count == artifact, set(count.items()) ^ set(artifact.items())
print('bounded', len(count), 'above', sum(k == 'exclusiveMinimum' for k in count.values()))

rules_file = (ROOT / '🧬️schema/🧬️mutations/🧭️edit-rules/🦀️.rs').read_text()
collections = {}
for own, body in [('', snapshot)] + list(snapshot['$defs'].items()):
    for field, spec in (body.get('properties') or {}).items():
        ref = (spec.get('items') or {}).get('$ref')
        if ref:
            collections[field] = ref.split('/')[-1]
edited, unmatched, labels, stricter = 0, [], {}, []
for m in re.finditer(r'SetFieldRule \{ path: "([^"]+)", kind: "([^"]+)", selectors: &\[[^\]]*\], value: "([^"]+)"', rules_file):
    path, kind, value = m.groups()
    parts = re.sub(r'\[[^\]]*\]', '', path).replace('.*', '').split('.')
    own = collections.get(parts[-2], '?') if len(parts) > 1 else ''
    field = parts[-1]
    dirs = [p for p in (ROOT / '🧬️schema/🧬️mutations').iterdir() if p.is_dir() and re.sub(r'^[^a-z]+', '', p.name) == kind]
    if len(dirs) != 1:
        unmatched.append((kind, 'dirs', len(dirs)))
        continue
    schema = dirs[0] / '🧬️schema/🔣️.json'
    before = schema.read_text()
    data = json.loads(before)
    spec = data['properties'].get(value)
    if not spec or spec.get('type') != 'number':
        continue
    label = (spec.get('x-semio-ui') or {}).get('label')
    if label:
        labels[(own, field)] = (label['en'], label['de'])
    if (own, field) not in count:
        if rule(own, field) is not None:
            unmatched.append((kind, own, field))
        continue
    key = count[(own, field)]
    if spec.get('minimum', 0) > 0 or spec.get('exclusiveMinimum', 0) > 0:
        stricter.append((kind, spec.get('minimum'), spec.get('maximum')))
        continue
    if spec.get(key) == 0 and not ({'minimum', 'exclusiveMinimum'} - {key}) & set(spec):
        continue
    here = re.search(r'"' + re.escape(value) + r'"\s*:\s*\{', before)
    assert here and len(re.findall(r'"' + re.escape(value) + r'"\s*:\s*\{', before)) == 1, (kind, value)
    end, depth = here.end(), 1
    while depth:
        depth += {'{': 1, '}': -1}.get(before[end], 0)
        end += 1
    block = re.sub(r'\s*"(?:minimum|exclusiveMinimum)"\s*:\s*0(?:\.0)?\s*,|,\s*"(?:minimum|exclusiveMinimum)"\s*:\s*0(?:\.0)?(?=\s*\})', '', before[here.end():end])
    block, n = re.subn(r'(\s*)"type"(\s*:\s*)"number"', lambda k: f'{k[0]},{k[1]}"{key}"{k[2]}0', block, count=1)
    assert n == 1, kind
    text = before[:here.end()] + block + before[end:]
    expect = {k: v for k, v in spec.items() if k not in ('minimum', 'exclusiveMinimum')} | {key: 0}
    assert json.loads(text)['properties'][value] == expect, kind
    schema.write_text(text)
    edited += 1
print('mutation schemas changed', edited, 'unmatched', unmatched[:20], len(unmatched))

fixed = 0
for path in sorted((ROOT / '🧪️tests/🧫️fixtures').rglob('*.json')):
    before = path.read_text()
    if 'duplicate-2' not in before and 'case-2' not in before:
        continue
    data = json.loads(before)

    def seed(o):
        changed = False
        if isinstance(o, dict):
            for coll, fields in SEED.items():
                for row in o.get(coll) or []:
                    if isinstance(row, dict):
                        for f in fields.split():
                            if row.get(f, 0) < 0:
                                row[f], changed = -row[f], True
            for case in o.get('accidentalCases') or []:
                for row in case.get('impact', []) + case.get('explosion', []) if isinstance(case, dict) else []:
                    for f, v in row.items():
                        if v < 0:
                            row[f], changed = -v, True
                        elif v == 0 and f in ('vehicleMass', 'vehicleSpeed'):
                            row[f], changed = 0.5, True
            for f in ('assumedDeltaT', 'deltaTM'):
                if o.get(f, 0) < 0:
                    o[f], changed = -o[f], True
            for v in o.values():
                changed |= seed(v)
        elif isinstance(o, list):
            for v in o:
                changed |= seed(v)
        return changed

    if seed(data):
        save(path, before, data)
        fixed += 1
print('stricter mutation schemas kept', stricter)
print('fixtures corrected', fixed)

missing = []
for (own, field) in count:
    spec = (snapshot if not own else snapshot['$defs'][own])['properties'][field]
    label = (spec.get('x-semio-ui') or {}).get('label')
    if label:
        labels[(own, field)] = (label['en'], label['de'])
    if (own, field) not in labels:
        missing.append(f'{own}.{field}')
print('without label', missing)
if '--rust' in sys.argv:
    const = lambda own: re.sub(r'(?<!^)([A-Z])', r'_\1', own).upper() or 'DOCUMENT'
    out = []
    for own in dict.fromkeys(o for o, _ in count):
        rows = [f'    {"above_zero" if k == "exclusiveMinimum" else "from_zero"}("{f}", ({json.dumps(labels.get((o, f), ("?", "?"))[0], ensure_ascii=False)}, {json.dumps(labels.get((o, f), ("?", "?"))[1], ensure_ascii=False)}), |r| r.{snake(f)}),' for (o, f), k in count.items() if o == own]
        out += [f'const {const(own)}: &[Bound<{own or "En1991Snapshot"}>] = &[', *rows, '];', '']
    pathlib.Path(sys.argv[sys.argv.index('--rust') + 1]).write_text('\n'.join(out))
