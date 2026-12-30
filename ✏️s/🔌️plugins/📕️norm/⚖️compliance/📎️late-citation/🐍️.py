"""📎️ Reference of the basis step a built check applies again when it cites further registry rows."""

import pathlib

SCHEMA = pathlib.Path(__file__).resolve().parent / "🧬️schema" / "🔣️.json"
LEADS = {"en": "Unverified basis, not a compliant verdict", "de": "Ungeprüfte Grundlage, kein Konformitätsnachweis"}
ASSUMED = {"en": "Own assumption, no norm value", "de": "Eigene Annahme, kein Normwert"}


def restated(text, lead, listed):
    """🧾️ `text` with its one list sentence under `lead` naming `listed`."""
    sentence = f"{lead}: {', '.join(listed)}."
    head, found, tail = text.partition(f"{lead}: ")
    if not found:
        return f"{text} {sentence}".strip()
    end = tail.find(". ")
    return head + sentence + (tail[end + 1:] if end >= 0 else "")


def cite(row, ids, registry):
    """📎️ `row` citing `ids`; `registry` maps an id to `verified`, `unverified` or the reason per language of an own assumption."""
    ndps = list(dict.fromkeys([*row["ndps"], *ids]))
    opened = [i for i in ndps if registry[i] != "verified"]
    status, text = row["status"], dict(row["explanation"])
    if opened and status in ("pass", "warning", "unverifiedBasis"):
        status = "unverifiedBasis"
        text = {language: restated(text[language], lead, opened) for language, lead in LEADS.items()}
    for i in ndps:
        if isinstance(registry[i], dict):
            for language, lead in ASSUMED.items():
                note = f"{lead}: {registry[i][language]} ({i})"
                if note not in text[language]:
                    text[language] = f"{text[language]} {note}".strip()
    return {"status": status, "ndps": ndps, "explanation": text}
