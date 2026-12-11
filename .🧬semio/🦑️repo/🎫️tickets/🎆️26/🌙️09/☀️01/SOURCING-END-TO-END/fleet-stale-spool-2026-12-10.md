# Old Local Fleet Upload Workers

The four detached uploaders in the private cutexp roots had six queued jobs at 17:32 UTC. Their jobs were about 19 hours old and the authored maximum queue age is 24 hours. The process owner intentionally detaches uploaders from builds. A missing process parent or the doctor’s orphan label is therefore insufficient to classify these workers as abandoned. No uploader was stopped, no queue data was deleted, and the active shared-cache uploader was excluded.

The uploader previously reset its idle clock and skipped queue refill whenever the fleet client was down. This prevents a worker from idling even with an empty spool and prevents age-based retirement of jobs until the client recovers. A source repair and separate regression are in progress. This is separate from the machine’s old fleet-daemon stage.
