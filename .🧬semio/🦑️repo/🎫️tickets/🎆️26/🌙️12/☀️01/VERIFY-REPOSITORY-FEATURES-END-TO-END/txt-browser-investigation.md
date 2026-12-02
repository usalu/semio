# TXT Browser Investigation

The prior natural-file acceptance on port 6073 reached the TXT editor but failed its first step: `no openArtifactFile command in the owner editor`. Its report recorded no browser faults. It did not test import, editing, saving, or reopening.

The current TXT editor source declares a UTF-8 natural-file codec. The framework editor builder mounts the natural-file commands when that codec is present. The failure alone does not distinguish an outdated served component from shell focus or command-presentation behavior.

A current natural-file replay against the existing port 6073 service was submitted through `repo capacity run --memory=1536`; it is waiting for machine capacity. No product defect has been confirmed.

The fresh 04:29 replay reproduced that result. A separate probe opened the TXT editor and found Open File and Save File in the ordinary Actions rail. The acceptance driver had searched only command-panel rows; it now uses the Actions rail with command-panel fallback. The next live run reached Open File and received `stdio.txt.unhandled-action` because the shell passed the transfer action to the guest.

The resolver prefers an action declaration over a same-ID command. The shell handled natural-file transfers only when a command address was present. The routing change recognizes a bare transfer only when the target app or its windows declare it; addressed commands still require the matching owner. The existing transfer switch performs the operation. A regression covers bare Open/Save and a forged owner. The pre-fix suite snapshot was inconclusive because the existing fixture omitted `panelTabs`; that fixture is corrected. Fresh regression and full browser runs are queued.

A lightweight Node check loaded the actual predicate bodies after the built-in TypeScript type stripper. Six cases passed: bare app and window actions, an undeclared bare verb, a valid addressed command, a forged owner, and an unrelated verb. This does not exercise the complete funnel or the live journey.

The full funnel regression and the post-fix browser run remained queued under the machine capacity governor beyond its five-minute wait warning. They have not produced post-fix verdicts. The edited acceptance driver, shell routing, transfer predicate, and test fixture are pending that verification.

The full input-funnel regression passed all eight cases on the current snapshot. The post-fix live browser then reached the picker, but importing `sample.txt` failed with `interactive-job.worker-continuation: UnsupportedOwner: natural-file format has no original controlled decoder`. TXT supplies UTF-8 conversion but leaves the framework decoder admission at its refusing default. Its snapshot stores a vector of lines and detects CRLF across the entire body; a complete bounded decoder needs to preserve those semantics across incremental turns, including split UTF-8 sequences, cancellation, and retirement. Enabling the single-turn path would only cover sources within the work limit. Editing, saving and reopening have not been verified.

A bounded TXT decoder is now authored for contiguous and paged original sources: it validates UTF-8 and counts lines in one pass, then discovers each line’s length and copies it in bounded turns with exact-capacity allocations. Tests cover step boundaries, malformed sequences, a bstr-checked large document, and paged admission/retirement. Rust compilation is underway; no decoder test, rebuilt component, or post-decoder browser verdict is available yet.

A pinned Rust standalone harness extracted the current decoder core with stubbed framework types and passed portable UTF-8/newline vectors at turn sizes 1–7, malformed UTF-8 cases, and a 300 KB line whose capacity stayed fixed during 37-byte turns. This checks parser behavior, not framework admission, retirement, or the compiled component. The Rust suite remains in dependency compilation.

The earlier decoder snapshot `52250ff83db5` compiled and passed three tests. It predates the final three-pass implementation and the independent/lifecycle tests. The current-source `e3f1e73806ed` run has started but was rebuilding most dependencies; component build and browser replay must follow a successful current-source run.

The current-source cargo run on snapshot `e3f1e73806ed` was killed by SIGKILL after about 58 minutes during plugin reactor dependency compilation, before the TXT tests. It has no test verdict. A retry is using the accumulated unit cache.

The retry on snapshot `192c0135d58a` reached STDIO contract dependencies but is waiting for the capacity broker to grow its 1536 MB grant by 232 MB for `semio_s_artifact_stdio_binary_mutations`. It has not yet reached the TXT tests. The live save and reopen checks remain outstanding.

The retry exhausted the 15-minute growth request; the fleet cache endpoint was unreachable and the scheduler started the same 15-minute request again. I cancelled this owned run to avoid a repeated pending build. It reported 666 units: 345 local hits, 268 compiled locally, and 53 offloaded; no current TXT test verdict. Re-run with an adequately sized admission when the host has capacity, then rebuild the component and replay the natural-file journey.
