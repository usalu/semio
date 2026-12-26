"""🐍️ Oracle: the stale plugins a playground variant loads, walked by Python over the same catalog documents."""
import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
rows = {row["pluginId"]: row for row in fixture["sources"]}
topics = {
    plugin: [item["topic"] for item in fixture["descriptors"].get(row["cratePath"].rsplit("/", 2)[0], {}).get("contributions", {}).get("topicContributions", [])]
    for plugin, row in rows.items()
}
pending = [next(row["pluginId"] for row in fixture["playgrounds"] if row["variant"] == sys.argv[2])]
selected = set()
while pending:
    plugin = pending.pop()
    if plugin in selected:
        continue
    selected.add(plugin)
    pending += rows[plugin]["dependsOn"]
    pending += [other for topic in rows[plugin]["consumes"] for other, contributed in topics.items() if topic in contributed]
print(json.dumps(sorted(selected & {row["pluginId"] for row in fixture["diagnostics"]})))
