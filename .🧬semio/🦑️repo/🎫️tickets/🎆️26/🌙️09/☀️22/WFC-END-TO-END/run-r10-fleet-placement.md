# Fleet Placement Follow-up

After the g1-m11 queue-timeout, `repo fleet run --help` lists `--seconds` as the overall operation time budget and no placement-specific wait. Its `--wait` option is for fleet collect, not fleet run.

At the next observation, `repo fleet why-not-ready g1-m02` reported setup ready and scheduler registration, while its fresh host status reported busy due to headroom, execution refusing, one queued request and headroom false. Setup readiness is not proof of present admission. No test was launched.

At 23:06, g1-m11 advertised a fresh free host, scheduler registration, zero queue and 9,127 MB available. A targeted Bitmap test-file submit was started under normal fleet command 20261220T230613953Z-1377-xvycnz. The local submitter stayed in resource preparation, seeking to grow from 559 to 2,048 MB, and submitted no worker test during five minutes under physical memory contention. The owned submitter was cancelled cleanly, exit 130. The existing native fallback Bitmap test is still queued locally.
