Run **`diff` then `prepare`**. Do not stage. Do not run `micro-commit stage`, `git add`, or `git add -A`.

```bash
repo micro-commit diff
```

`diff` prints a **bounded digest of the index**, never the raw patch: a checkpoint spans thousands of files and millions of lines, so the digest's size depends only on its row and byte budgets. It holds, in order:

1. the tally (`×files +added -removed A created M modified D deleted`),
2. the **areas the bullets must cover** (the same areas `prepare` checks),
3. the bullets the script adds by itself for new tickets (do not repeat them),
4. a **tree** of at most 80 rows whose heaviest folders are opened first (a row ending in `/` is a closed folder),
5. **excerpts** (≤48 KB): ticket plans first, then ticket notes, skills/READMEs/features, schemas and focused edits, one per folder group.

Read it **silently** (do not paste it to the user). Unstaged and untracked paths are not part of this commit. If stdout is empty, do not invent bullets and do not stage anything to create a diff — run `prepare` with empty stdin and reply with its error fence.

When an area is unclear, drill down instead of reading everything — each call is bounded too:

```bash
repo micro-commit diff [--rows N] [--bytes N] -- <path>…
repo micro-commit diff --patch -- <path>…
```

`--patch` prints the raw patch of the named paths only and refuses to run without paths. Never read the whole raw patch (`git diff --cached`).

When the digest is non-empty, write 1–8 bullets from **this** digest only — not chat memory. **Cover every listed area** (see below)—the script rejects commits that skip an entire area. **Sort by impact**: highest-impact bullet first, then descending (never alphabetical or file-path order); the tree's weights (`×files`, `+`/`-` lines) show where the bulk of the change is. For each line, choose **whatever single emoji best fits that specific change** (no fixed palette).

```bash
repo micro-commit prepare [gc|gp|g.] <<'EOF'
{emoji}{highest-impact change from the diff}
{emoji}{next change}
EOF
```

(`prepare` uses the index as it already is and does not run `git add`. Success prints **only** the commit message on stdout.)

**Metrics:** the footer counts the **index** (what the commit records). Every blob is counted once and cached by object id in the git directory (`compose-metrics-blobs`), so after a commit only the changed blobs are counted and `prepare` costs one `git diff --cached --numstat` plus seconds. Only the first run on a machine (or after the cache file is deleted) reads every blob; it reports `scan` progress on stderr and stops on cancel. `repo micro-commit metrics` prints the footer alone without preparing anything. Never start a second `prepare` while one is running, and never interrupt solely because stdout is quiet.


