import os, subprocess
exe = '.cache/b/r/m/u/l/d/b/debug/build/semio-s-artifact-stdio-xlsx-base/b72e095fbb63cc9a/out/mounted_store-b72e095fbb63cc9a'
source = '🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs'
env = dict(os.environ, RUST_MIN_STACK='16777216')
cmd = ['lldb', '--batch', '-o', 'breakpoint set --file "' + source + '" --line 231', '-o', 'run', '-o', 'thread backtrace', '--', exe, '--exact', 'mounted_xlsx_relationship_publication_reopens', '--nocapture']
try:
    subprocess.run(cmd, env=env, timeout=50, check=False)
except subprocess.TimeoutExpired:
    print('debugger timed out')
