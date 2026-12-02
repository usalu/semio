# 🛡️ Warden Cancellation of Frozen Release Driver

The structured warden alarm at 2026-12-01 04:35:49 UTC recorded \`bun-eval\` PID 28519 with 912 MB against an attributed 1,881 MB grant. It was cancelled for \`danger\`, not for an absent grant or a kind cap. At that tick pressure was critical, swap-out was 867.65 MB/s, available memory 2,203 MB and headroom 3,186 MB; the trigger was compressed memory. The alarm states the subject was within its grant and was selected because the host was in danger. The same tick suspended a 2,858 MB slice worker and cancelled a separate foreign git read.

\`grantedWardenSubjectsV1\` assigns a live grant to subjects below its process in the process table; the recorded grant confirms attribution for this cancellation. The warden's danger decision treats OS critical pressure as severe and may cancel a within-grant subject after less protected candidates. A grant is therefore not a guarantee of survival during physical danger.

\`repo capacity run --memory=<MB> --cpu=1 -- <command>\` remains the supported reservation route, with the normal governor and warden. Waiting for pressure and swap traffic to settle and reducing concurrent load can reduce risk; neither a larger reservation nor a parallelism setting guarantees survival under severe host pressure. No guard was changed and no process was interrupted.
