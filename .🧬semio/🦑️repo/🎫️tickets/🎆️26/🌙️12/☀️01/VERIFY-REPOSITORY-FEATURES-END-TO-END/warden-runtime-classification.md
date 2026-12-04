# Warden Runtime Classification

The schema formerly matched Vite, TypeScript, Vitest and Vitest worker paths anywhere after Bun or Node. A repo launcher carrying a later tool command could therefore become the heavy tool subject and be stopped with its whole tree.

The executable patterns now identify the direct runtime program operand. They support quoted and unquoted POSIX and Windows paths, standalone runtime flags, known flags with separate values and the end-of-options marker. Root patterns recognize pinned Bun paths on Windows and quoted paths. A launcher remains a root for its real child.

The language-neutral fixture covers the reported wrapper, other tool names in wrapper arguments, true tool children, separate and inline runtime flags, quoted paths and Windows separators. A separate Python token-based oracle checks those expectations independently of the schema regex; the actual TypeScript classifier checks the same expectations and a root/child process tree.

Validation: the new executable regression failed before the schema change and passed afterward; all 9 matcher tests and all 3 selected existing schema/classification tests passed. The source limits check passed. The live browser and replay were not controlled.
