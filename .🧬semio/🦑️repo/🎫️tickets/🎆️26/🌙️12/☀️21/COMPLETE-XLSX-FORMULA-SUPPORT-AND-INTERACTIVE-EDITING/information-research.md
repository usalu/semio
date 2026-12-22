# Information and reference functions

Implemented ISFORMULA, FORMULATEXT, ISREF, ISODD, ISEVEN, TYPE, N and ERROR.TYPE, with neutral fixture and formula-text cache invalidation regression. Function-call results that might produce references and array formula references remain unsupported because the scalar evaluator does not retain those references. Unsupported error literals remain unresolved.

The independent formulas library passed 13 scalar/error oracle cases. Openpyxl confirmed preservation of the original formula text and formula cell classification. Rustfmt parsed the module, but reported formatting differences. Native compilation and tests are coordinated separately.
