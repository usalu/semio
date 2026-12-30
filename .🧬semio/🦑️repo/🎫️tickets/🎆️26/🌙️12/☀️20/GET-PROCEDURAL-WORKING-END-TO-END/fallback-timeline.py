"""🕰️ The evaluation events of a traced run from the drag on: scheduled dispatches, commands, extension calls and answers, faults: `fallback-timeline.py <log>`."""
import re, sys

started = False
for line in open(sys.argv[1]):
    if "MARK-DRAG" in line:
        started = True
        continue
    if not started:
        continue
    m = re.match(r"([\d.]+) (\w+) (.*)", line)
    if not m:
        continue
    t, level, body = m[1], m[2], m[3]
    out = None
    if body.startswith("[sched"):
        out = body[:150]
    elif body.startswith("[trace in]"):
        rid = re.search(r'requestId:"(r\d+)"', body)
        if "commandPage" in body and re.search(r"cursor:\{[^}]*kind:1,", body):
            name = re.search(r"#(?:editor|viewer)\.([A-Za-z]+)", body)
            window = re.search(r"(generation[23]d[a-z-]*preview|procedural-preview|generation[23]d-main|procedural-main)", body)
            out = f"CMD {rid[1]} {name[1] if name else '?'} {window[1] if window else ''}"
        elif 'kind:"completed"' in body:
            out = f"ANSWER {rid[1]} " + body[body.find('payload:{req:') + 9:][:110]
    elif body.startswith("[trace out]"):
        effects = []
        for tag, detail in re.findall(r'\{tag:"(dispatch-action|invoke-extension|publish-event)",val:\{(.{0,220})', body):
            if tag == "dispatch-action":
                effects.append("dispatch " + re.search(r'action:"(\w+)"', detail)[1])
            elif tag == "invoke-extension":
                capability = re.search(r'capability:"([\w.]+)"', detail)
                effects.append("invoke " + (capability[1] if capability else "?"))
            else:
                effects.append(tag)
        if '"ok":false' in body or "ok:false" in body:
            effects.append("ERROR " + body[:200])
        if effects:
            rid = re.search(r'requestId:"(r\d+)"', body)
            out = f"  -> {rid[1] if rid else ''} " + ", ".join(effects)
    elif level in ("error", "pageerror") or re.search(r"owner-not-current|overtaken|refus|\[gate\]|dragged|eval ", body):
        if "[stack]" not in body and not body.startswith("    "):
            out = f"{level}: {body[:200]}"
    elif line.split(" ", 2)[1] == "dragged":
        out = body
    if level == "dragged":
        out = "DRAG " + body
    if out:
        print(t, out)
