import unittest

class Schedule(unittest.TestCase):
    def test_terminal_schedules(self):
        for cancel_at in range(7):
            states = ["lookup", "lookup-release", "preview", "preview-release", "handoff"]
            visited = []
            for i, state in enumerate(states):
                if i == cancel_at:
                    visited.append("close")
                    break
                visited.append(state)
            if cancel_at < len(states):
                self.assertNotIn("handoff", visited)
                self.assertEqual(visited[-1], "close")
            else:
                self.assertEqual(visited[-1], "handoff")
            if "preview" in visited:
                self.assertLess(visited.index("lookup-release"), visited.index("preview"))
            if "handoff" in visited:
                self.assertLess(visited.index("preview-release"), visited.index("handoff"))

if __name__ == "__main__":
    unittest.main()
