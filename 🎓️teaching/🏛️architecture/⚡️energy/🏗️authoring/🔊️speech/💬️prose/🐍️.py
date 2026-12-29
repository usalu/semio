"""💬 Prose of a German clause the way a lecturer says it: joined thousands, units in words, ranges and signs spoken.

Formulas are spoken by the sibling ``🗣️lexicon`` before the text arrives here; its unit names are reused.
"""

from __future__ import annotations

import hashlib
import importlib
import json
import re
from pathlib import Path

_lexicon = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🗣️lexicon.🐍️")
SpeechError = _lexicon.SpeechError
RULES = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
SPACE = "[ \u00a0\u2009\u202f]"
NUMBER = r"\d+(?:,\d+)?"


def fingerprint() -> str:
    """🧬 Identity of the pronunciation rules, so a changed rule renews the recordings."""
    return hashlib.sha256(Path(__file__).read_bytes() + Path(__file__).with_name("🔣️.json").read_bytes()).hexdigest()[:8]


def _units() -> dict[str, tuple[str, str]]:
    names = {symbol: name["de"] for symbol, name in _lexicon.LEXICON["units"].items() if "_" not in symbol} | RULES["units"]
    return {symbol: (name, name) if isinstance(name, str) else (name["one"], name["other"]) for symbol, name in names.items()}


def pronounce(text: str) -> str:
    """🗨️ Spoken German of one clause without formulas; raises ``SpeechError`` for a sign without a spoken form."""
    units = _units()
    text = re.sub(rf"(?<=\d){SPACE}(?=\d{{3}}(?!\d))", "", text)
    for written, spoken in RULES["words"].items():
        text = text.replace(written, spoken)
    text = re.sub(rf"(?<=\d){SPACE}?[–-]{SPACE}?(?=\d)", " bis ", text)
    text = re.sub(rf"(?<![\w)])[−–-](?=\d)", "minus ", text)
    symbols = "|".join(re.escape(symbol) for symbol in sorted(units, key=len, reverse=True))

    def quantity(match):
        number, symbol = match.groups()
        one, other = units[symbol]
        return f"{RULES['one'].get(one, 'ein')} {one}" if number == "1" else f"{number} {other}"

    text = re.sub(rf"(?<![\d,])({NUMBER}){SPACE}?({symbols})(?![\w²³/])", quantity, text)
    text = re.sub(rf"(?<![\w/])({'|'.join(re.escape(s) for s in units if len(s) > 1)})(?![\w²³/])", lambda match: units[match.group(1)][1], text)
    text = text.replace("–", ",")
    for sign, spoken in RULES["signs"].items():
        text = text.replace(sign, f" {spoken} ")
    text = "".join(" " if character in "\n\u00a0\u2009\u202f" else character for character in text if character not in RULES["silent"])
    unknown = sorted({character for character in text if not character.isalnum() and character not in RULES["allowed"]})
    if unknown:
        raise SpeechError(f"no spoken form for {' '.join(unknown)!r} in {text!r}")
    return re.sub(r"\s+", " ", re.sub(r"\s+([,.;:?!])", r"\1", text)).strip()
