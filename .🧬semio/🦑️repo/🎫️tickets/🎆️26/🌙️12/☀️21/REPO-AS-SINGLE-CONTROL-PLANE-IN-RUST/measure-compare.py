import os,statistics,subprocess,sys,time
binaries=sys.argv[1:]
commands=[["--version"],["--help"],["capacity","status"],["claim","list"],["fleet","status"],["scheduler","status"],["fleet","why-not-ready"],["tools","verify"],["limits","🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🦀️.rs"]]
environment={**os.environ,"SEMIO_LANGUAGE":"en"}
def once(binary,command):
    start=time.perf_counter()
    try: code=subprocess.run([binary,*command],env=environment,stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=8).returncode
    except subprocess.TimeoutExpired: code="timeout"
    return (time.perf_counter()-start)*1000,code
for command in commands:
    samples={binary:[] for binary in binaries}
    for _ in range(3):
        for binary in binaries: samples[binary].append(once(binary,command))
    for index,binary in enumerate(binaries):
        times=[time for time,_ in samples[binary]]
        print(f"{' '.join(command):18} {index} median {statistics.median(times):8.1f} ms  max {max(times):8.1f} ms  exit {sorted({str(code) for _,code in samples[binary]})}")
