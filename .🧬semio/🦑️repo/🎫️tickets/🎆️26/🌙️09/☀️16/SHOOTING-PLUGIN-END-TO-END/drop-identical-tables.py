"""🧬️ Removes a `[workspace.dependencies.<name>]` table that repeats an earlier one of the same manifest word for word. Tables that differ stay and are listed; then it exits 1."""
import os, re, sys

differing = []
for root in ("✏️s", "🌎️hub", "🧰️framework"):
    for folder, folders, files in os.walk(root):
        folders[:] = [name for name in folders if name not in ("node_modules", "target", ".cache", "🗑️generated")]
        if "Cargo.toml" not in files:
            continue
        path = os.path.join(folder, "Cargo.toml")
        text = open(path, encoding="utf8").read()
        seen, kept = {}, []
        for table in re.split(r"(?m)^(?=\[)", text):
            head = table.split("\n", 1)[0].strip()
            if head.startswith("[workspace.dependencies."):
                if head in seen and seen[head].strip() == table.strip():
                    print("removed", path, head)
                    continue
                if head in seen:
                    differing.append(f"differs {path} {head}")
                seen.setdefault(head, table)
            kept.append(table)
        if len("".join(kept)) != len(text):
            open(path, "w", encoding="utf8").write("".join(kept))
print("\n".join(differing))
sys.exit(bool(differing))
