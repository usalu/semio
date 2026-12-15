import sys
p="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🧪️tests/🧫️fixtures/📄️oracle.json"
s=open(p).read()
pairs=[('"    run: repo doctor  Move the worktree to an APFS volume (or ext4, NTFS, xfs, btrfs on other systems) and let the replica bootstrap it there.",','"    ask the owner: Move the worktree to an APFS volume (or ext4, NTFS, xfs, btrfs on other systems) and let the replica bootstrap it there.  (inspect: repo doctor)",',2),
('"    ausführen: repo doctor  Den Arbeitsbaum auf ein APFS-Volume verschieben (auf anderen Systemen ext4, NTFS, xfs, btrfs) und die Replik ihn dort aufbauen lassen.",','"    Eigentümer fragen: Den Arbeitsbaum auf ein APFS-Volume verschieben (auf anderen Systemen ext4, NTFS, xfs, btrfs) und die Replik ihn dort aufbauen lassen.  (ansehen: repo doctor)",',1)]
for a,b,n in pairs:
    assert s.count(a)==n; s=s.replace(a,b)
open(p,"w").write(s)
