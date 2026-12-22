# Design Notes

## Preserved Source Rationale

<a id="source-notes-1"></a>

### 🦀️.rs:1

💡️ Inference access: discovery, execution and the job quartet over ONE service model. Every
plugin's committed `🔣️.json` declares its inference roster — `contributions.inference_services`
plus every `artifact_contributions[].inferences` row, each with its published payload contract —
and that roster is the only source this module reads services from; no plugin id is hardcoded.

- `inference_list` answers discovery from the declared roster. A service that takes caller input publishes its input schema
  in every listing; a read or run without a required field is refused naming that field.
- `inference_get` and `semio://artifact/{id}/inference/{schema}` answer the value of the artifact as it is now: the retained
  result of exactly this content, else the job already computing it, else a fresh run. Reading changes nothing.
- `inference_submit`/`inference_events`/`inference_cancel`/`inference_approve` run one declared
  service as a job (`💼️jobs`): in its plugin's guest here, or — for a service the bound hub
  publishes in `features.inferenceServices` — on the hub, through the route family it publishes.
  A guest result whose contract declares a commit action is offered as a proposal; approving it
  invokes that action on the document through `ActionAdapter`, the normal edit path.
- `inference_run` is the sibling of submit without a proposal: it needs only the inference and the artifact. A run that is
  still going after a short wait answers with a job handle for `job_get`/`job_cancel`. Every default, cap and wait lives in
  `💰️server-budgets`; the revision is derived from the artifact's content stamp.
- A run has no fixed end. It ends when it answers, when it is cancelled, at the caller's `maximumElapsedMilliseconds`, or
  when no host turn, intermediate result or progress report happens for `INFERENCE_STALL_MILLISECONDS`
  (`👁️run-watch`). The whole-operation fuel and retained totals are unbounded; every host turn keeps its own limits.
- A service may publish intermediate results while it runs. `job_get`, `semio://job/{handle}` and `inference_events` show
  the newest one as `partial` (`complete: false`). It is never retained and never the answer for a content digest; one
  above 1 MiB is skipped and journaled as `partial-too-large`.

Schema: `🧬️schema/🔣️.json`. Laws: `🧫️fixtures/💼️inference-service-law.json`,
`🧫️fixtures/⏱️binding-cancellation-law.json`, and the hub wire corpus
Installed owner declarations bind request and reply codecs.
