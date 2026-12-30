from collections import Counter
import json
from pathlib import Path
import re
import sys


def hosted_names(table):
    """🧪 Derive the hosted verdict names from the held case table."""
    locales = table["locales"]
    routes = {route["id"] for route in table["routes"]}
    if len(routes) != len(table["routes"]) or len(routes) != 15 or locales != ["en", "de"]:
        raise ValueError("Expected 15 distinct Norm routes with English and German")
    language = " and ".join(locales)
    names = {
        f"the {route} route loads, draws, round-trips its fixture picker, runs fault free, mounts its pane and shows no missing translation in {language}"
        for route in routes
    } | {f"the {route} editor opens an ordered Norms overview in English and German" for route in routes}
    names.update((
        "the EN 1992 remedy applies and undoes with exact utilization, status and geometry revisions",
        "DIN 4108 publishes the selected check from its hosted command form",
        "the DIN 4108 catalogue selects the Table 3 result for Inspection with the keyboard",
    ))
    localized = (
        "the DIN already-authored room imports and removes hourly evidence",
        "the DIN already-authored room edits and clears local comfort evidence",
        "the DIN ventilation system records and removes inspection documentation",
        "DIN envelope inputs and steady airflow round-trip independently",
        "the DIN V 18599 editor saves, reopens and clears monthly PV evidence",
        "DIN wind evidence saves, reports twelve months and clears",
        "the DIN V 18599 editor saves and clears the extended thermal-bridge correction",
        "the cooled office saves and clears façade daylight evidence",
        "the cooled office saves and clears artificial-light room geometry",
        "the ISO 16757 property sheet saves and clears Type 5 geometry",
        "the ISO 16757 geometry draft saves, reports and clears a symbol",
        "the selected ISO box downloads as IFC",
        "the selected ISO box downloads as STEP",
        "ISO 16757 removes and undoes a selection condition",
    )
    names.update(f"{case} in {locale}" for case in localized for locale in locales)
    return routes, names


def verify(log, table):
    """🧾 Check one real snapshot-hosted Bun result and exact named coverage."""
    log = re.sub(r"\x1b\[[\d;]*m", "", log)
    start = re.compile(r"Running the Norm browser routes at https?://\S+ against the snapshot source")
    end = "Norm browser routes passed / Norm-Browserrouten bestanden"
    if len(start.findall(log)) != 1 or log.count(end) != 1:
        raise ValueError("Expected exactly one snapshot launch and one successful pre/post source check")
    child = log[start.search(log).end():log.index(end)]
    records = re.findall(r"\((pass|skip|fail)\) ([^\r\n]+)", child)
    passed = Counter(re.sub(r" \[[\d.]+m?s\]$", "", name) for state, name in records if state == "pass")
    failed = sorted(name for state, name in records if state != "pass")
    routes, expected = hosted_names(table)
    missing = sorted(name for name in expected if passed[name] != 1)
    summary = re.findall(r"(?m)^\s*(\d+) (pass|skip|fail)\s*$", child)
    counts = {state: int(count) for count, state in summary}
    if missing or failed or len(expected) != 61 or len(summary) != len(counts):
        raise ValueError(f"Missing or repeated hosted results: {missing}. Skips or failures: {failed}")
    if counts.get("pass") != passed.total() or counts.get("fail") != 0 or counts.get("skip", 0) != 0:
        raise ValueError(f"Inconsistent Bun summary: {counts}, named passes: {passed.total()}")
    return {"hostedPasses": len(expected), "totalPasses": counts["pass"], "skips": 0, "failures": 0, "routes": sorted(routes)}


if __name__ == "__main__":
    log_path, fixture_path = map(Path, sys.argv[1:])
    verdict = verify(log_path.read_text(), json.loads(fixture_path.read_text()))
    print(json.dumps(verdict))
