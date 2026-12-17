from pathlib import Path
r=Path(__file__).resolve().parents[7]
plugin=r/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
macro=(plugin/'📣️macros/⚛️wp4-reactor/🦀️.rs').read_text(encoding='utf-8')
wit=(plugin/'🧬️schema/📜️codec.wit').read_text(encoding='utf-8')
owned=(plugin/'🧬️schema/🔁️persistent-local/🦀️.rs').read_text(encoding='utf-8')
for stale in ('plugin_artifact_query_original','semio_owned_query_original_v1','async fn query_original('): assert stale not in macro, stale
for stale in ('query-original:', 'original-query-result', 'original-query-pending'): assert stale not in wit, stale
for stale in ('CodecOriginalQueryInput','CodecOriginalQueryResult'): assert stale not in owned, stale
job=(plugin/'⚛️reactor/🏃️runtime/🧰️ops/📄️document/🧬️original-query-job.rs').read_text(encoding='utf-8')
assert 'OriginalQueryActorReceiver' in job and 'OriginalQueryFactory' in job
assert 'layout.original-query' in (r/'✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔎️original-body/query-factory.rs').read_text(encoding='utf-8')
print('PASS retired immediate ABI and retained Source-bound query contract')
