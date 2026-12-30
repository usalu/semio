# Fleet readiness at 13:42

One bounded read-only sample: Linux g1-m04 and Windows g1-m05 remain offline with stale readiness. Since the previous sample, g1-server changed from idle execution to busy: one running and three queued, CPU 94.8%, load 54.83, memory available 12122 MB. Fleet readiness still does not recognize it as a worker. No exact source witness or eligible worker was established, and no dispatch or provisioning was performed.
