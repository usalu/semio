"""📇️ Writes the proposed EN 1990 registry rows for values that exist only in the program; the output is a proposal, the registry is not touched."""
import json, pathlib
HERE = pathlib.Path(__file__).parent
KN = ["1", "2", "3", "4", "5", "6", "8", "10", "20", "30", "inf"]
KNOWN = [2.31, 2.01, 1.89, 1.83, 1.80, 1.77, 1.74, 1.72, 1.68, 1.67, 1.64]
UNKNOWN = [None, None, 3.37, 2.63, 2.33, 2.18, 2.00, 1.92, 1.76, 1.73, 1.64]
DESIGN = [4.36, 3.77, 3.56, 3.44, 3.37, 3.33, 3.27, 3.23, 3.16, 3.13, 3.04]
LIFE = {1: (10, 10), 2: (10, 30), 3: (15, 30), 4: (50, 50), 5: (100, 100)}
values = [(f"working-life.category-{c}.{side}", "Table 2.1", f"{side} working life, category {c}", years, "a") for c, pair in LIFE.items() for side, years in zip(("min", "max"), pair)]
values += [("a2.working-life", "A2.1(1)", "working life of a bridge", 100, "a")]
values += [(f"annex-b.{key}.rc{n}", clause, f"{symbol} for {of}{n}", n, "") for key, clause, symbol, of in (("dsl", "Table B4", "DSL", "RC"), ("il", "Table B5", "IL", "RC"), ("rc-of-cc", "B3.2", "RC", "CC")) for n in (1, 2, 3)]
values += [(f"annex-d.{key}.n-{n}", clause, f"{symbol}, n = {n}", k, "") for key, clause, symbol, row in (("k-n.v-known", "Table D1", "k_n, V known", KNOWN), ("k-n.v-unknown", "Table D1", "k_n, V unknown", UNKNOWN), ("k-d-n.v-known", "Table D2", "k_d,n, V known", DESIGN)) for n, k in zip(KN, row) if k is not None]
values += [("form.alpha_dominant", "C.7", "alpha of the dominant variable outside the range", 1.0, ""), ("form.alpha_other", "C.7", "alpha of the other variable outside the range", 0.4, "")]
rows = [{"id": f"ndp.en1990.{key}", "code": "EN 1990", "part": "", "clause": clause, "symbol": symbol, "recommended": float(value), "naDe": float(value), "unit": unit, "source": {"document": "DIN EN 1990", "edition": "to be recorded at verification", "locator": clause}, "status": "unverified", "specRef": "coded limits 2026-12-23: value as used by the artifact", "asWritten": "", "evidence": "source not yet found (recollection). UNVERIFIED: number taken from the program, not read from the printed standard."} for key, clause, symbol, value, unit in values]
(HERE / "en1990-registry-rows-2026-12-23.json").write_text(json.dumps(rows, ensure_ascii=False, indent=1) + "\n")
print(len(rows))
