"""🚦️ The verdict order of compliance checks, Python twin of `CheckStatus::severity` and `governing_check`."""

import json
import pathlib
from typing import Any, Iterable, List, Optional, Tuple

SCHEMA = pathlib.Path(__file__).resolve().parent / "🧬️schema" / "🔣️.json"


def verdict_order() -> List[str]:
    """📖️ The committed statuses from most to least severe."""
    return json.loads(SCHEMA.read_text(encoding="utf8"))["enum"]


def severity(status: str) -> int:
    """🚦️ The rank of a status: the higher, the more severe; an unknown status is an error."""
    order = verdict_order()
    return len(order) - 1 - order.index(status)


def governing(items: Iterable[Any], verdict) -> Optional[Any]:
    """👑️ The item that stands for the group: most severe status, then highest utilisation, then the first; `verdict` reads `(status, utilisation)` of an item."""
    def rank(item: Any) -> Tuple[int, float]:
        status, utilisation = verdict(item)
        return severity(status), -1.0 if utilisation is None else utilisation

    return max(items, key=rank, default=None)


def reported_utilisation(items: Iterable[Any], verdict) -> Optional[float]:
    """📶️ The utilisation a group reports: that of the governing item among those with a ratio, None when none has one."""
    best = governing([item for item in items if verdict(item)[1] is not None], verdict)
    return None if best is None else verdict(best)[1]
