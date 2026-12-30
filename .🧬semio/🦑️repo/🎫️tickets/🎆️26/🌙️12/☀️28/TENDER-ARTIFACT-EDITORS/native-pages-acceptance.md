# Native Pages acceptance runner

After the actual current-source Tender local-site build has completed and its release output has been qualified, pass that explicit output directory to the runner:

```sh
repo tools exec --light node -- <ticket>/accept-native-pages.mjs <qualified-distribution>
```

The runner creates a disposable checkout under the ticket generated directory, stages it through `repo dev static-site`, revalidates the candidate against its receipt with the real installer, serves it through the authored loopback server and runs `verify-integrated-pages.mjs`. It rechecks the candidate and then runs the actual Pages checkout installer in dry-run mode with the candidate receipt and, when needed, the verified historical baseline. The installer enforces the held source owner and target ownership. The disposable candidate and server are cleaned up. A successful dry run does not update Pages.

For an explicitly authorized local checkout update, run the same command with `--install` after the qualified build is available. The runner performs all staging, receipt checks, browser smoke and target dry-run again before installation. The existing installer preserves `.git`, CNAME and README. It does not commit, push or deploy. A local-site owner lease establishes the output's owner and held bytes; it does not by itself prove the output is built from the current source, so source qualification is an upstream prerequisite and must not be inferred from this runner.

Seven isolated sequence tests passed, including each publication refusal and smoke failure: none reached installation. The shared language-neutral acceptance sequence was also checked with Ajv against an independent schema. A nonexistent source was rejected before staging. No real candidate, smoke, dry-run, or Pages installation was attempted in this preparation; a current-source distribution is still required. Test doubles verify the runner's ordering, while the actual installer remains responsible for receipt and checkout validation.
