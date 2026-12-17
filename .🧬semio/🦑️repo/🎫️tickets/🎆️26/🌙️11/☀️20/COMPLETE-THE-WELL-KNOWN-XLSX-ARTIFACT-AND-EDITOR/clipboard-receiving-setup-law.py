import unittest

def anticipate(quantum, remaining, setup, *, exact=False, loaned=True, pending=False):
    if exact or not loaned or pending or not any(setup):
        return quantum
    return tuple(min(q, max(0, r - s)) for q, r, s in zip(quantum, remaining, setup))

class ReceivingSetup(unittest.TestCase):
    def test_trace(self):
        actual = anticipate((64, 1048576), (64, 1048576), (1, 81))
        self.assertEqual(actual, (63, 1048495))
        self.assertEqual(tuple(a+b for a,b in zip(actual,(1,81))), (64,1048576))
    def test_exact_and_pending_unchanged(self):
        for kw in ({'exact':True}, {'loaned':False}, {'pending':True}):
            self.assertEqual(anticipate((64,1048576),(64,1048576),(1,81),**kw), (64,1048576))
    def test_bounds(self):
        for available in range(10):
            for setup in range(available+1):
                for requested in range(available+1):
                    (result,)=anticipate((requested,),(available,),(setup,))
                    self.assertLessEqual(result+setup,available)
                    self.assertLessEqual(result,requested)

unittest.main()
