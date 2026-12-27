import unittest
from pathlib import Path
from unittest.mock import patch

from pages_plan_check import verify_plan

SITE = Path("/verified-pages")
OLD = {"index.html", "old.js", ".nojekyll", "404.html"}
LIVE = OLD | {"CNAME", "README.md", "favicon.svg"}
PLAN = f"""packing 1/1 foo
write assets/new.js
write index.html
remove old.js
keep .nojekyll
keep 404.html
keep favicon.svg
Would publish 5 files, 78 bytes, to {SITE}: 2 written, 1 removed, 3 unchanged
"""


class PagesPlanTest(unittest.TestCase):
    def assert_rejected(self, contents):
        with self.assertRaises(ValueError):
            verify_plan(contents, SITE, OLD)

    def test_exact_flat_plan(self):
        with patch.object(Path, "exists", lambda file: file.relative_to(SITE).as_posix() in LIVE):
            self.assertEqual(verify_plan(PLAN, SITE, OLD), {"write": 2, "remove": 1, "keep": 3, "bytes": 78})

    def test_flat_promotion_matches_the_accepted_candidate(self):
        plan = PLAN.replace("Would publish", "Would promote")
        staged = {"assets/new.js", "index.html", ".nojekyll", "404.html", "favicon.svg"}
        with patch.object(Path, "exists", lambda file: file.relative_to(SITE).as_posix() in LIVE):
            self.assertEqual(verify_plan(plan, SITE, OLD, (staged, 78))["bytes"], 78)
            for candidate in ((staged, 77), (staged | {"unreported.js"}, 78)):
                with self.assertRaises(ValueError):
                    verify_plan(plan, SITE, OLD, candidate)

    def test_invalid_facts(self):
        with patch.object(Path, "exists", lambda file: file.relative_to(SITE).as_posix() in LIVE):
            self.check_invalid_plans()

    def check_invalid_plans(self):
        for changed in (
            PLAN.replace("old.js", "README.md"),
            PLAN.replace("old.js", "missing.js"),
            PLAN.replace("favicon.svg", "unknown.svg"),
            PLAN.replace("assets/new.js", "CNAME"),
            PLAN.replace("assets/new.js", "../outside.js"),
            PLAN.replace("assets/new.js", ".git/config"),
            PLAN.replace("assets/new.js", "404.html"),
            PLAN.replace("write assets/new.js\n", ""),
            PLAN.replace("keep .nojekyll", "keep other"),
            PLAN.replace("verified-pages", "other-pages"),
            PLAN.replace("1 removed", "2 removed"),
            PLAN + PLAN,
        ):
            with self.subTest(changed=changed):
                self.assert_rejected(changed)


if __name__ == "__main__":
    unittest.main()
