# hermetic-reads (step F, first part; tests only, NOT RUN)

Independent, deletes nothing. `sh apply.sh` checks, `sh apply.sh --apply` applies.

Eight test files of `🧹️cleanup/🎛️command`, `👁️presence` and `🪞️copy-freshness` take the environment, Python and Cargo
from the hermetic ports, which the law `🎟️admission/🧪️tests/🧼️hermetic` asks for. The law's own Python scan no longer
names one of them on the tree copy. The files were not executed: test runs were stopped for memory.
