"""🧾️ The table of the final report from the files the lane wrote, as markdown rows on standard output: final.py <GEN> <people.txt> <catalog humans folder>. Per person the digest of the catalog file of this moment, whether the takeover table (`table.sh`) and the proof (`prove.sh`) are of that digest, the largest share of a distance limit per scale (`exact.ts`, unrounded), guard, `validateAsset`, sweep and check CLI of the table, and gate, scan, matrix cells by status and the clean checks of the proof."""
import hashlib, os, re, sys

gen, people, humans = sys.argv[1:4]
PERCENT = re.compile(r"([\d.]+)%")
rows, proven = [], 0
for name in open(people).read().split():
    digest = hashlib.sha256(open(os.path.join(humans, name, "🔣️.json"), "rb").read()).hexdigest()[:16]
    read = lambda p: open(p, encoding="utf8").read() if os.path.exists(p) else ""
    table, proof = read(f"{gen}/table/{name}.txt"), read(f"{gen}/proof/{name}.txt")
    current = lambda text: f"sha-256 {digest}," in text.split("\n", 1)[0] and "same file at the end: yes" in text
    shares = []
    for scale in (50, 100, 200, 500):
        m = re.search(rf"^{name} 1:{scale} limit .*$", table, re.M)
        shares.append("%.1f" % max(float(x) for x in PERCENT.findall(m.group(0))) if m else "–")
    largest = re.search(r"largest share ([\d.]+)% (\w+)", table)
    guard = all(s in table for s in ("silhouette: OK", "validate: 0 issues", "sweep: 0 findings"))
    check = "✓" if re.search(r"^check: exit 0 ✓", table, re.M) else "✗"
    clean = len(re.findall(r"^gate exit 0 hard findings: 0|^scan exit 0|silhouette: OK|validate: 0 issues|sweep: 0 findings|^distance: .*largest [0-9]+%$|^check: exit 0 ✓|^matrix exit 0 .* 0 fail|^same file at the end: yes", proof, re.M))
    cells = re.search(r"cells: (\d+) ok, (\d+) unavailable, (\d+) fail.*status (\{.*\})", proof)
    soft = "–" if not cells else ", ".join(f"{v} {k}" for k, v in sorted(eval(cells.group(4)).items()) if k != "ok") or "none"
    ok = current(table) and current(proof) and guard and check == "✓" and clean == 9 and largest and largest.group(2) == "WITHIN"
    proven += bool(ok)
    rows.append(f"| `{name}` | `{digest}` | {' / '.join(shares)} | {largest.group(1) if largest else '–'} | {'OK' if guard else 'NOT CLEAN'} | {check} | {clean}/9{'' if current(proof) else ' (other digest)'} | {cells.group(1) + ' ok, ' + cells.group(3) + ' fail' if cells else '–'} | {soft} | {'yes' if ok else 'NO'} |")
print("| Person | File (sha-256) | Largest share of the distance limit in %, 1:50 / 1:100 / 1:200 / 1:500 | Largest | Guard, `validateAsset`, sweep | Check CLI | Proof chain | Matrix cells of 252 | Matrix cells that are not `ok` | Proven |")
print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
print("\n".join(rows))
print(f"\n{proven} of {len(rows)} proven")
