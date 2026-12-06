# Resident host worker memory

The public host status returned an empty worker-memory list with one plan in flight. OS process inspection simultaneously showed a live graph worker under that host using over 5 GiB RSS. The original host process was serving clients, so we left it running.

A maintained neutral fixture with an independent Python oracle reproduced the empty list when the pool size was a function of host capacity. Both recent sample retention and public status rendering passed the callback itself to Array.slice. Both now use the same evaluated limit as scheduling. In the repaired source the dynamic-limit fixture and the live in-process service-status fixture passed 20 assertions, including a status request arriving while a plan was still running. These tests establish sample visibility. They do not establish that the graph plan's memory demand decreased.
