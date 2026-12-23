"""📊️ One line per gateway trace: polls, drive steps, last guest fuel, guest instructions the profiler saw and the last load progress."""
import re,sys
t=open(sys.argv[1],errors='replace').read()
steps=[int(x) for x in re.findall(r'poll-turn drive_steps=(\d+)',t)]
fuel=re.findall(r'execution fuel spent=Some\((\d+)\)',t)
progress=re.findall(r'poll \d+ at [\d.]+s: \w+ \d+/\d+',t)
profile=re.findall(r'\[guest-profile\] (\d+) instructions',t)
turns=len(re.findall(r'\[load-trace\] turn t=',t))
print(f"polls={len(steps)} steps={sum(steps)} turns={turns} fuel={fuel[-1] if fuel else 0} profiled={len(profile)}x200M last={progress[-1] if progress else '-'}")
