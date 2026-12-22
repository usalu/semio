from pathlib import Path
import subprocess

ticket = Path(__file__).parent
generated = ticket / '🗑️generated'
generated.mkdir(parents=True, exist_ok=True)
limit = 1024 * 1024
count = blobs = total = malformed = large = large_bytes = 0
with (generated / 'git-object-inventory.stderr').open('wb') as errors, (generated / 'git-object-candidates.txt').open('wb') as candidates, (generated / 'git-large-candidates.txt').open('wb') as large_candidates:
    process = subprocess.Popen(['repo', 'tools', 'exec', 'git', '--', 'cat-file', '--batch-all-objects', '--unordered', '--batch-check=%(objectname) %(objecttype) %(objectsize)'], stdout=subprocess.PIPE, stderr=errors)
    try:
        for line in process.stdout:
            count += 1
            fields = line.split()
            if len(fields) != 3 or not fields[2].isdigit():
                malformed += 1
                continue
            size = int(fields[2])
            if fields[1] == b'blob' and size <= limit:
                candidates.write(fields[0] + b'\n')
                blobs += 1
                total += size
            elif fields[1] == b'blob':
                large_candidates.write(fields[0] + b'\n')
                large += 1
                large_bytes += size
            if count % 100000 == 0:
                print(f'{count} objects inventoried, {blobs} candidate blobs', flush=True)
        code = process.wait()
    finally:
        if process.poll() is None:
            process.terminate()
            process.wait()
report = f'# Git object inventory\n\nExit {code}; inventoried {count} objects, with {blobs} blobs at most {limit} bytes totalling {total} bytes, and {large} larger blobs totalling {large_bytes} bytes. Malformed lines: {malformed}. The inventory includes packed and loose objects; objects above the limit were not selected.\n'
(ticket / 'git-object-inventory.md').write_text(report)
print(report, flush=True)
