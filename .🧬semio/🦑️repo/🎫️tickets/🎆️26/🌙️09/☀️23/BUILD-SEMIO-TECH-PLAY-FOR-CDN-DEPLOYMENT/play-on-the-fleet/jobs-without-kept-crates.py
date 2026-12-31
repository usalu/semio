"""🧺️ Own crates to compile when a machine keeps nothing between jobs: one job per component against one job per workspace that names all its components (crates inside one job compile once). Usage: python3 -I jobs-without-kept-crates.py <closures.json>... Counts by crate name; two feature sets of one crate count once, so these are lower figures for a joint job."""
import collections
import json
import sys

rows = {row["component"]: row for path in sys.argv[1:] for row in json.load(open(path)) if row.get("names")}
groups = collections.defaultdict(list)
for row in rows.values():
    groups[row["workspace"]].append(row)
joint = {place: len(set().union(*(set(row["names"]) for row in group))) for place, group in groups.items()}
single = sum(len(set(row["names"])) for row in rows.values())
print(f"components {len(rows)}, workspaces {len(groups)}, most components in one workspace {max(map(len, groups.values()))}")
print(f"one job per component: {single}\none job per workspace: {sum(joint.values())}\ndifferent crate names in all: {len(set().union(*(set(row['names']) for row in rows.values())))}")
for place, count in sorted(joint.items(), key=lambda item: -len(groups[item[0]]))[:4]:
    print(f"  {len(groups[place]):3} components, {count:5} crates  {place}")
