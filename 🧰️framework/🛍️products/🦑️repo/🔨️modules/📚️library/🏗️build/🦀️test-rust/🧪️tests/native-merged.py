"""Check native test-rust contract cases with independent collections and assertions."""

import json
from collections import defaultdict
from pathlib import Path


def main():
    cases = json.loads(Path(__file__).with_suffix(".json").read_text(encoding="utf-8"))
    for row in cases["grouping"]:
        package_filters = defaultdict(set)
        binaries = {}
        for package, binary, filters in row["parts"]:
            binaries[package] = binary
            package_filters[package].update(filters)
        groups = row["groups"]
        assert sorted(package for group in groups for package in group) == sorted(package_filters), row
        for group in groups:
            assert len({binaries[package] for package in group}) == len(group), row
            assert len({frozenset(package_filters[package]) for package in group}) == 1, row
        for left, right in zip(groups, groups[1:]):
            combined = left + right
            assert (len({binaries[package] for package in combined}) < len(combined)
                    or len({frozenset(package_filters[package]) for package in combined}) > 1), row
    for row in cases["verdicts"]:
        if False in row["evidence"]:
            expected = "failed"
        elif row["status"] or None in row["evidence"]:
            expected = "split" if row["shared"] else "failed"
        else:
            expected = "ok"
        assert expected == row["expected"], row
    print(f'{len(cases["grouping"])} grouping and {len(cases["verdicts"])} verdict cases passed')


if __name__ == "__main__":
    main()
