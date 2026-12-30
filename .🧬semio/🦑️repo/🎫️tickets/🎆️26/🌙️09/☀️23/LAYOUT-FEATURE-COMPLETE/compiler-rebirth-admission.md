# Compiler rebirth admission

Registered Darwin compiler placement formerly bypassed lane setup, preventing an explicitly requested rebirth of an undersized child. Admission now runs authorized setup before resolving the registered placement, including after a rebirth. Retained store reentry keeps its existing live ownership. Setup retains its authorization, platform, committed child, sizing and lease checks.

A focused TypeScript parser regression failed before the change and passed afterwards. It checks admission ordering without mounting, retiring or rebirthing a child. No actual rebirth was attempted. Original authority permits run, run-many, test, cargo, dependencies sync/ensure, cache gc, dev playground and tools setup all; whether an outer components command retains its own original authority requires observation.
