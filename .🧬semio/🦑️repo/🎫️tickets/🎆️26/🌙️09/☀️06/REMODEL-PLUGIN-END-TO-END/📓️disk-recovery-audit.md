# Read-only disk recovery audit

At inspection `.cache/f/runs` contained approximately 2,248 MiB of output logs belonging to records whose metadata stated a finished exit; approximately 10 MiB remained in records without a confirmed finished exit. No log contents were inspected. Completion is not proof of disposability. `repo cache gc --dry-run --area=run-records --reclaim=2GiB --json --language=en` returned no removal plans and zero freed bytes, so this audit recommends no deletion.

The official `repo cache dedupe --dry-run --area=vite-products,bazel-outputs,bazel-workspaces --json --language=en` reported no targets. The current published site, ticket candidate artifacts, active/offloaded worker caches, and pinned source are protected; no bytes from them were inspected or changed. Generated ticket subtrees measured from filesystem metadata included a largest single tree of roughly 220 MiB, insufficient alone for the requested 2 GiB.

Root separately identified finished-log duplicates and is preserving paths and bytes by controlled APFS clone swaps; that action and its verification are outside this read-only audit. No confidently disposable additional 2 GiB candidate was established.
