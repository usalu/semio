"""🧪 Tests of feed-pool.py on made-up tries and on pool files in a temporary folder. Usage: python3 -I feed-pool-tests.py"""
import importlib.util, json, os, subprocess, sys, tempfile, time, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("feed", os.path.join(HERE, "feed-pool.py"))
feed = importlib.util.module_from_spec(spec)
spec.loader.exec_module(feed)
P = [{"id": "a", "crates": ["base", "a"]}, {"id": "b", "crates": ["base", "b"], "behind": ["a", 600]}, {"id": "c", "crates": ["c"], "needs": "a"}]


def one(piece, state, since=0, broken=()):
    return {"piece": piece, "state": state, "since": since, "broken": set(broken)}


def picks(tries, now=10000, most=6):
    return [(piece["id"], number) for piece, number in feed.choose(P, tries, now, most)]


class Choose(unittest.TestCase):
    def test_the_lead_goes_first_and_alone(self):
        self.assertEqual(picks([]), [("a", 1)])
        self.assertEqual(picks([one("a", "lying", None)]), [])
        self.assertEqual(picks([one("a", "taken", 9500)]), [])

    def test_the_others_follow(self):
        self.assertEqual(picks([one("a", "taken", 9400)]), [("b", 1)])
        self.assertEqual(picks([one("a", "green", 9900)]), [("b", 1), ("c", 1)])
        self.assertEqual(picks([one("a", "green", 9900)], most=1), [("b", 1)])

    def test_a_broken_crate_closes_all_that_need_it(self):
        self.assertEqual(picks([one("a", "red", 1, ["base"])]), [])
        self.assertEqual(picks([one("a", "red", 1, ["a"])]), [("b", 1)])

    def test_a_cut_piece_enters_again_three_times_at_most(self):
        self.assertEqual(picks([one("a", "cut", 9900)]), [("a", 2)])
        self.assertEqual(picks([one("a", "cut", 9900)] * 3), [])

    def test_each_choice_of_machines_has_its_own_room(self):
        many = [{"id": f"x{n}", "only": ["m1"]} for n in range(3)] + [{"id": f"y{n}"} for n in range(3)]
        for state in ("lying", "aside"):
            self.assertEqual([piece["id"] for piece, _ in feed.choose(many, [one("x0", state, None)], 1, 2)], ["x1", "y0", "y1"])

    def test_a_line_laid_aside_is_left_to_the_pool(self):
        self.assertEqual(picks([one("a", "cut", 9900), one("a", "aside", None)]), [])

    def test_an_empty_answer_is_not_repeated(self):
        self.assertEqual(picks([one("a", "empty", 9900)]), [])


class Files(unittest.TestCase):
    def test_one_way_through_the_files(self):
        with tempfile.TemporaryDirectory() as top:
            folder = os.path.join(top, "logs", "day")
            os.makedirs(folder)
            pieces, pool, taken = os.path.join(top, "pieces"), os.path.join(folder, "pool.jsonl"), os.path.join(folder, "pool-taken.jsonl")
            write = lambda path, *lines: open(path, "a").writelines(json.dumps(line) + "\n" for line in lines)
            run = lambda: subprocess.run([sys.executable, "-I", os.path.join(HERE, "feed-pool.py"), pieces, folder, "--once"], check=True, capture_output=True, text=True).stderr
            lines = lambda: feed.rows(pool)
            write(pool, {"id": "theirs"})
            write(pieces, {"id": "x", "rank": 8}, {"id": "y", "needs": "x", "crates": ["k"]})
            run(), run()
            self.assertEqual(lines(), [{"id": "theirs"}, {"id": "x", "rank": 8}])
            write(taken, {"id": "x", "state": "taken", "by": "g1-m17", "at": 5}, {"id": "x", "state": "done", "by": "g1-m17", "at": 9, "job": "x@m17.1"})
            write(os.path.join(folder, "queue-g1-m17.results.jsonl"), {"id": "x@m17.1", "exit": 0})
            self.assertIn("empty", run())
            self.assertEqual(len(lines()), 2)
            os.makedirs(os.path.join(top, "x@m17.1-out"))
            write(os.path.join(top, "x@m17.1-out", "file"), 1)
            self.assertIn("green", run())
            self.assertEqual(lines()[-1], {"id": "y"})

    def test_only_a_job_that_began_counts_as_started(self):
        with tempfile.TemporaryDirectory() as folder:
            steps, path = [{"id": "x", "state": "taken", "by": "g1-m22"}], os.path.join(folder, "queue-g1-m22-x@m22.1.log")
            self.assertIsNone(feed.started(folder, steps))
            open(path, "w").write("2026-12-31T22:43:23 waits: 2896 MB grantable\n")
            self.assertIsNone(feed.started(folder, steps))
            open(path, "a").write("2026-12-31T22:48:49 job 30c9 after 5 s\n")
            self.assertEqual(time.strftime("%H:%M:%S", time.localtime(feed.started(folder, steps))), "22:48:49")
            self.assertIsNone(feed.started(folder, [*steps, {"id": "x", "state": "back", "by": "g1-m22"}]))

    def test_verdicts(self):
        red = [["error: could not compile `semio-x` (lib) due to 1 previous error", 1]]
        self.assertEqual([feed.verdict({"exit": 1, "red": red}, False), feed.verdict({"exit": 1, "red": []}, False), feed.verdict({"exit": None}, False)], ["red", "cut", "cut"])
        self.assertEqual(feed.broken_crates({"red": red}), {"semio-x"})


unittest.main()
