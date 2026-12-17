# BIM native growth observation

The retained `prototype-00-lean` log showed `semio_framework_value_control_physical` waiting with no running compiler, followed by two successful 3 MiB growth grants (2048→2051→2054 MiB). The same log then proceeded to control-contract, allocation-return, retirement-contract, paged-list, retirement-frontier and trace compiler admissions. The observation therefore resolved as transient; it does not prove a persistent positive-feedback stall.

The native broker growth policy calculates the extra amount from the rounded predicted need and current allowance, accounts separately for measured non-compiler overhead, and may retry admission when its live facts change. Small increments can therefore be legitimate; the log alone does not establish whether the two asks arose from rounding, changing overhead, or a retry. The normal host gate admitted them. No live override, restart, source edit or capacity bypass was used.
