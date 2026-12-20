# Lag and Collection Follow-up

The worker view reported 115 fleet events pending while `why-not-ready` said `replica-catching-up`. A subsequent structured replica status showed 15 events behind across four origins. The changing count is consistent with the daemon applying events while peers publish; the earlier convergence record was still timestamped `1797783069175`, so it is not evidence that the present queue is clear.

`repo fleet collect status 11aea1380e95` reported that the previously submitted dry-run request remains `requested`; the original requester was also still running. No terminal collection result or cleanup was observed.
