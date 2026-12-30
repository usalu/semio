"""👥 Check peer selection uses current canonical cell identity fields."""
from pathlib import Path
import re

contract = Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🦀️.rs").read_text()
owner = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🧵️instance-root/🦀️.rs").read_text()
fields = set(re.findall(r"pub\s+(\w+)\s*:", re.search(r"struct TableCellPick<'a>\s*\{(.*?)\}", contract, re.S).group(1)))
literal = re.search(r"TableCellPick\s*\{([^{}]*)\}", owner).group(1)
used = set(re.findall(r"\b(\w+)\s*:", literal))
assert used == fields, (used, fields)
assert "interaction.peers.iter().filter_map" in owner
assert "domain.selected.iter().any(|id| matches(id))" in owner
assert "peers_selecting_matching" not in owner
print("peer selection uses current table pick and exact domain selection")
