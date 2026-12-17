#!/usr/bin/env python3
"""🔎 Bound selected release lock reachability; Cargo features and targets are not evaluated."""
import collections
import json
import pathlib
import sys
import tomllib

root, plan_path, missing_path = map(pathlib.Path, sys.argv[1:])
plan = json.loads(plan_path.read_text())
missing = [json.loads(line) for line in missing_path.read_text().splitlines() if line.startswith('{')]
for release in (plan['passes'][0], plan['passes'][-1]):
    manifest = release['manifest']
    lock = tomllib.loads((root / manifest).with_name('Cargo.lock').read_text())['package']
    names = collections.defaultdict(list)
    for package in lock:
        names[package['name']].append(package)
    parents = {}
    queue = collections.deque()
    for name in release['packages']:
        for package in names[name]:
            key = (package['name'], package['version'], package.get('source', ''))
            parents[key] = None
            queue.append(package)
    while queue:
        package = queue.popleft()
        parent = (package['name'], package['version'], package.get('source', ''))
        for spec in package.get('dependencies', []):
            parts = spec.split()
            for child in names[parts[0]]:
                if len(parts) > 1 and child['version'] != parts[1]:
                    continue
                if len(parts) > 2 and child.get('source', '') != parts[2].strip('()'):
                    continue
                key = (child['name'], child['version'], child.get('source', ''))
                if key not in parents:
                    parents[key] = parent
                    queue.append(child)
    row = next(row for row in missing if row['manifest'] == manifest)
    wanted = set(row['missing'])
    reached = {f'{name}-{version}': key for key in parents for name, version, source in [key] if source.startswith('registry+') and f'{name}-{version}' in wanted}
    chains = {}
    for name in ('fast-srgb8-1.0.0', 'geo-0.31.0', 'palette-0.7.6', 'wasmtime-47.0.3', 'tokio-1.54.2', 'serde-1.0.230'):
        if name not in reached:
            continue
        chain = []
        cursor = reached[name]
        while cursor:
            chain.append(f'{cursor[0]} {cursor[1]}')
            cursor = parents[cursor]
        chains[name] = chain[::-1]
    print(json.dumps({'manifest': manifest, 'roots': len(release['packages']), 'missing_total': len(wanted), 'reachable_upper_bound': len(reached), 'unreachable': sorted(wanted - reached.keys()), 'example_chains': chains}, ensure_ascii=False))
