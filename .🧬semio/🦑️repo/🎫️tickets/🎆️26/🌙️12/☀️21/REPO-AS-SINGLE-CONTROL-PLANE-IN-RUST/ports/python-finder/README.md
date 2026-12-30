# python-finder

`sh apply.sh` checks, `sh apply.sh --apply` writes. Nothing applied.

## Why the interpreter was not seen

Environments moved from `.cache/b/d/m/python/environments/<project>-<16 hex>` to `.cache/b/d/m/py/<project>-<8 hex>` (`layout.environments` = `py`). The environment on this machine is from before that move. Its ready receipt carries exactly the current `pyproject.toml` and `uv.lock` digests, so nothing is stale but the place. A virtual environment cannot be moved, so it is rebuilt, not pointed at.

## Changes

1. The finder says where it looked and names each environment it does not take, with the reason (other manifest, other lock, other platform, other place, interpreter gone). Against this checkout it now reads: "no interpreter at …/py/workspace-4e096734; …/python/environments/workspace-4e0967347c06989d was rejected: it matches this lock but lies where this checkout no longer keeps environments; `repo dependencies sync` builds it at the new place from the cache on this disk, without fetching".
2. Synchronizing Python tries `uv sync` offline first; the download consent and the fleet mirror come only when that fails.
3. `repo dependencies sync` and `ensure` with downloads off now do the Python step before the refusal (`sync` still refuses the JavaScript part afterwards).

## Proven, and not

An offline `uv sync --locked` into a scratch directory, with a clone of this machine's uv cache and the network denied by the sandbox, installed the whole environment. The new tests pass (diagnosis 2 against Python, disk-first 1 against SQLite, environment 6), neighbours unchanged, no new type errors. **Not run:** `repo dependencies sync` itself. So after applying, one `repo dependencies sync` (or `--all`) on the machine is what builds the environment; it should fetch nothing.
