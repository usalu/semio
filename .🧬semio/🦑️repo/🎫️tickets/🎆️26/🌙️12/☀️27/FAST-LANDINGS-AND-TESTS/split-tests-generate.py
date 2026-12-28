"""Builds `split-tests-stage`: splits the three slow test files verbatim into files by subject plus one kit each. Run: python3 split-tests-generate.py"""
import hashlib, importlib.util, json, os, re, shutil, sys

sys.dont_write_bytecode = True

CHECKOUT = "/Users/ueli/Documents/semio"
SHARE = os.path.expanduser("~/.local/share/semio")
STAGE = SHARE + "/split-tests-stage"
BASES = [SHARE + "/blob-test-stage/tree", SHARE + "/b7-2-source-stage/tree", SHARE + "/round-record-5a8-stage/tree", SHARE + "/5a8-1-stage/tree", CHECKOUT]
FW = "🧰️framework"
CACHING = FW + "/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching"
UNIT = CACHING + "/🦀️cargo/🗃️unit-cache/🧪️tests"
FLEET = CACHING + "/🦀️cargo/🗃️unit-cache/🛰️fleet/🧪️tests"
PROCESS = FW + "/🔨️modules/🏃️process"
NATIVE = PROCESS + "/📦️artifacts/🏗️native-build/🧪️tests"
TEST = "🟦️.ts"
bases, written, deleted = {}, {}, []


def read(path):
    for base in BASES:
        if os.path.isfile(os.path.join(base, path)):
            return open(os.path.join(base, path), encoding="utf8").read()
    raise SystemExit("no base: " + path)


def keep_base(path):
    data = read(path).encode()
    digest = hashlib.sha256(data).hexdigest()
    os.makedirs(STAGE + "/base", exist_ok=True)
    open(STAGE + "/base/" + digest, "wb").write(data)
    bases[path] = digest


def write(path, text):
    if path not in bases:
        if any(os.path.isfile(os.path.join(base, path)) for base in BASES):
            keep_base(path)
        else:
            bases[path] = None
    written[path] = text
    target = os.path.join(STAGE, "tree", path)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    open(target, "w", encoding="utf8").write(text)


def swap(text, old, new, count=1):
    found = text.count(old)
    if found != count:
        raise SystemExit(f"expected {count} of {old!r}, found {found}")
    return text.replace(old, new)


START = re.compile(r"^(import\b|const |let |type |function |async function |test\(|for\(|/\*\*|process\.|afterAll\(|registerIsolatedBuildTestV1\()")


def chunks(source):
    out, doc = [], ""
    for line in source.split("\n"):
        if START.match(line):
            if line.startswith("/**") and line.rstrip().endswith("*/"):
                doc += line + "\n"
                continue
            out.append(doc + line)
            doc = ""
        elif doc:
            doc += line + "\n"
        else:
            out[-1] += "\n" + line
    return [chunk.rstrip() for chunk in out]


def declared(chunk):
    body = re.sub(r"^(/\*\*.*\*/\n)+", "", chunk)
    head = re.match(r"(?:async )?(const|let|function|type)\s+(\w+)", body)
    if not head:
        return []
    names = [head.group(2)]
    if head.group(1) not in ("const", "let"):
        return names
    depth, index, quote = 0, head.end(), []
    while index < len(body):
        char = body[index]
        if quote and quote[-1] in "'\"`":
            if char == "\\":
                index += 1
            elif char == quote[-1]:
                quote.pop()
            elif quote[-1] == "`" and body[index:index + 2] == "${":
                quote.append("{")
                index += 1
        elif char in "'\"`":
            quote.append(char)
        elif char == "/" and body[index - 1] in "=(,:":
            index += 1
            while body[index] != "/":
                index += 2 if body[index] == "\\" else 1
        elif char in "([{":
            depth += 1
            if quote:
                quote.append("{") if char == "{" else None
        elif char in ")]}":
            if quote and quote[-1] == "{" and char == "}":
                quote.pop()
                if quote and quote[-1] == "`":
                    index += 1
                    continue
            depth -= 1
        elif char == "," and depth == 0:
            more = re.match(r",\s*(\w+)\s*(=|:)", body[index:])
            if more:
                names.append(more.group(1))
        elif char == ";" and depth == 0:
            break
        index += 1
    return names


def uses(name, text):
    if name in ("test", "expect", "spyOn", "afterAll"):
        return re.search(r"(?<![\w$.\-\"'`/])" + name + r"(?=\(|\.(?:each|skip|if)\b)", text) is not None
    return re.search(r"(?:(?<![\w$.])|(?<=\.\.\.))" + re.escape(name) + r"(?![\w$])", text) is not None


def deeper(specifier):
    if specifier == ".":
        return ".."
    if specifier.startswith("../"):
        return "../" + specifier
    if specifier.startswith("./"):
        return "../" + specifier[2:]
    return specifier


def move(text):
    for pattern in (r'(\bfrom\s*")([^"]+)(")', r'(\bimport\(")([^"]+)(")', r'(\bnew URL\(")([^"]+)(",\s*import\.meta\.url)', r'(\bresolve\(import\.meta\.dir,")([^"]+)(")', r"(\bfrom ')([^']+)(')"):
        text = re.sub(pattern, lambda m: m.group(1) + deeper(m.group(2)) + m.group(3), text)
    return text


def imports_for(statements, text):
    lines = []
    for statement in statements:
        head, tail = re.match(r"^import\s*(.*?)\s*(from\s*[\"'].*)$", statement, re.S).groups()
        clause = head[5:] if head.startswith("type ") else head
        prefix = "type " if head.startswith("type ") else ""
        braces = re.search(r"\{(.*)\}", clause, re.S)
        default = clause.split("{")[0].strip().rstrip(",").strip()
        names = [n.strip() for n in braces.group(1).split(",") if n.strip()] if braces else []
        kept = [n for n in names if uses(n.split(" as ")[-1].removeprefix("type ").strip(), text)]
        parts = ([default] if default and uses(default, text) else []) + (["{" + ",".join(kept) + "}"] if kept else [])
        if parts:
            lines.append("import " + prefix + ",".join(parts) + " " + tail.rstrip(";") + ";")
    return lines


def split(folder, source, groups, kit_doc, forced, extra_imports, order=lambda name: name):
    """`groups`: folder name -> (docstring, [test markers]); every test chunk must be claimed by exactly one marker."""
    parts = chunks(source)
    statements = [p for p in parts if p.startswith("import")] + extra_imports
    rest = [p for p in parts if not p.startswith("import")]
    tests = [p for p in rest if re.search(r"^(test\(|for\((?=.*(?:const name=|test\())|registerIsolatedBuildTestV1\()", re.sub(r"^(/\*\*.*\*/\n)+", "", p))]
    helpers = [p for p in rest if p not in tests]
    body = {name: [] for name in groups}
    for chunk in tests:
        first = re.sub(r"^(/\*\*.*\*/\n)+", "", chunk).split("\n")[0]
        owners = [name for name, (_, markers) in groups.items() for marker in markers if marker in first]
        if len(owners) != 1:
            raise SystemExit(f"{folder}: {len(owners)} owners for {first[:90]}")
        body[owners[0]].append(chunk)
    names = [declared(h) for h in helpers]

    def closure(text):
        need, grew = set(), True
        while grew:
            grew = False
            for i, h in enumerate(helpers):
                if i not in need and any(uses(n, text + "".join(helpers[j] for j in need)) for n in names[i]):
                    need.add(i)
                    grew = True
        return need

    needs = {name: closure("\n".join(body[name])) for name in groups}
    kit = {i for i, h in enumerate(helpers) if sum(i in n for n in needs.values()) >= 2 or any(f in h for f in forced)}
    while True:
        more = closure("\n".join(helpers[i] for i in kit)) - kit
        if not more:
            break
        kit |= more
    local = {name: needs[name] - kit for name in groups}
    seen = kit.union(*local.values())
    for i, h in enumerate(helpers):
        if i not in seen:
            kit.add(i)
    users = "\n".join("\n".join(body[n]) + "\n" + "\n".join(helpers[i] for i in local[n]) for n in groups)

    def exported(i):
        if "hang" not in names[i] and not any(uses(n, users) for n in names[i]):
            return helpers[i]
        return re.sub(r"^((?:/\*\*.*\*/\n)*)(?=(?:async )?(?:const|let|function|type) )", r"\1export ", helpers[i])

    kit_text = "\n".join(exported(i) for i in sorted(kit))
    shared = [n for i in sorted(kit) for n in names[i] if any(uses(n, users) for n in [n])]
    write(f"{folder}/🧰️kit/{TEST}", move("\n".join(imports_for(statements, kit_text)) + "\n\n" + kit_doc + "\n" + kit_text + "\n"))
    for name, (doc, _) in groups.items():
        text = "\n\n".join([helpers[i] for i in sorted(local[name])] + body[name])
        text = re.sub(r"\}\s*,\s*[0-9][0-9_]*\s*\)\s*;?[ \t]*$", "});", text, flags=re.M)
        from_kit = [n for n in shared if uses(n, text)]
        types = {n for i in kit for n in names[i] if re.match(r"(?:/\*\*.*\*/\n)*type ", helpers[i])}
        head = imports_for(statements, text)
        head = [re.sub(r'^import \{(.*)\} from "bun:test";$', lambda m: 'import {' + m.group(1) + ',setDefaultTimeout} from "bun:test";', line) for line in head]
        listed = ",".join(("type " if n in types else "") + n for n in ["hang"] + [n for n in from_kit if n != "hang"])
        write(f"{folder}/{name}/{TEST}", move("\n".join(head)) + f'\nimport {{{listed}}} from "../🧰️kit/{TEST}";\n\n{doc}\nsetDefaultTimeout(hang);\n\n' + move(text) + "\n")
    keep_base(f"{folder}/{TEST}")
    deleted.append(f"{folder}/{TEST}")


def deadline_import(up):
    return [f'import {{processTestSuiteDeadlineMillisecondsV1}} from "{up["helper"]}";', f'import suites from "{up["table"]}" with {{type:"json"}};']


shutil.rmtree(STAGE + "/tree", ignore_errors=True)
shutil.rmtree(STAGE + "/base", ignore_errors=True)


def unit_cache():
    source = read(f"{UNIT}/{TEST}")
    source = swap(source, "toBeLessThan(6*150+4000)", "toBeLessThan(stretchedBudgetMillisecondsV1(6*150+2*policy.lock.heartbeatMilliseconds))")
    source = swap(source, "row.acquired-killed).toBeLessThan(5000)", "row.acquired-killed).toBeLessThan(stretchedBudgetMillisecondsV1(2*policy.lock.heartbeatMilliseconds+1000))")
    source = swap(source, "toBeLessThan(bounds.maximumLockWaitMs+", "toBeLessThan(stretchedBudgetMillisecondsV1(bounds.maximumLockWaitMs)+")
    source = swap(source, '["RUSTUP_HOME","CARGO_HOME","RUSTUP_TOOLCHAIN"]', '["RUSTUP_HOME","CARGO_HOME","RUSTUP_TOOLCHAIN","SEMIO_OFFLOAD"]')
    source = swap(source, "process.env.RUSTUP_TOOLCHAIN??=pinnedToolchain;", 'process.env.RUSTUP_TOOLCHAIN??=pinnedToolchain;\nprocess.env.SEMIO_OFFLOAD="never";')
    source = swap(source, "env:{HOME:process.env.HOME,...toolchainEnvironment,PATH:", "env:{HOME:process.env.HOME,SEMIO_CAS_ROOT:process.env.SEMIO_CAS_ROOT,...toolchainEnvironment,PATH:", 2)
    doc = re.search(r"^/\*\* 🏁️.*\*/$", source, re.M).group(0)
    source = swap(source, doc + "\n", "")
    source = swap(source, "const base=cargoScratchSessionV1();", 'const base=cargoScratchSessionV1();\nconst hang=processTestSuiteDeadlineMillisecondsV1(suites,"cargo-unit-cache-processes");')
    budget = "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts"
    extra = deadline_import({"helper": "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/⏳️deadline/🟦️.ts", "table": "../../../🗂️suites/🔣️.json"}) + [f'import {{stretchedBudgetMillisecondsV1}} from "{budget}";']
    split(UNIT, source, {
        "📐️pure-rules": ("/** 📐️ The rules of the unit cache that need no compiler: schema, parsing, keys, lanes, cleanup plans, admission memo, launch environment and messages. */", ["test(\"the schema is closed", "command lines parse", "response files expand", "dependency files parse", "the first-level key", "lane identifiers", "cleanup plans follow", "one Cargo process owns a lane", "the launcher block", "an admission memo", "operator messages", "lost the object", "absent or foreign lane", "launcher that was not started"]),
        "🎰️claim-queue": ("/** 🎰️ Claims and compile slots across separate OS processes: exclusion, takeover from a killed holder, first-in-first-out and idle waiting. */", ["a per-unit claim", "a holder killed", "compile slots never exceed", "waiters of a full slot pool"]),
        "👥️shared-units": ("/** 👥️ Concurrent sessions of one workspace compile every shared unit exactly once. */", ["three sessions build"]),
        "🎯️focused-lane": ("/** 🎯️ The focused crate builds incrementally in its own lane. */", ["the focused crate compiles"]),
        "🧾️publication": ("/** 🧾️ What a session publishes and what cleanup removes again: failures, publication timing and collection. */", ["a compiler failure is returned", "the publish event measures", "cleanup removes by recency"]),
        "🪞️cargo-oracle": ("/** 🪞️ A plain Cargo build and sccache as independent oracles of names, bytes and hit counts. */", ["cached artifacts carry"]),
        "🏗️script-runs": ("/** 🏗️ Build script runs shared between lanes. */", ["build script runs are shared"]),
        "📡️broker-replay": ("/** 📡️ Cache hits replayed to the build broker behind the real scheduler. */", ["cache hits are reported"]),
        "🪆️compiler-stand-in": ("/** 🪆️ The compiler stand-in: bare PATH, wrapper chains and jobserver descriptors. */", ["build scripts that exec", "a build script that runs the compiler", "the stand-in survives", "the stand-in reports"]),
    }, doc, ["process.env.", "ajv.addSchema"], extra)


def clock_ports():
    """The smallest ports that let a test decide the fleet tier's time bounds: the client's call deadline and the unit's clock. Without them nothing changes."""
    folder = f"{CACHING}/🦀️cargo/🗃️unit-cache/🛰️fleet"
    path = f"{folder}/📡️client/{TEST}"
    text = read(path)
    text = swap(text, "world:Readonly<{fetch?:FleetRequestV1}>={}):FleetClientV1{", "world:Readonly<{fetch?:FleetRequestV1;deadline?:typeof withDeadline}>={}):FleetClientV1{")
    text = swap(text, "const answer=await withDeadline(init.transfer?", "const answer=await (world.deadline??withDeadline)(init.transfer?")
    write(path, text)
    path = f"{folder}/{TEST}"
    text = read(path)
    text = swap(text, "keyComponents?:KeyComponentsV1}>;", """keyComponents?:KeyComponentsV1;clock?:FleetClockV1}>;

/** 🕰️ The time the fleet tier decides by: the milliseconds now and a pause that does not keep the process alive. */
export type FleetClockV1=Readonly<{now():number;after(milliseconds:number):Promise<void>}>;
const systemClockV1:FleetClockV1={now:()=>Date.now(),after:milliseconds=>new Promise(done=>{const wait=setTimeout(done,milliseconds);wait.unref?.();})};""")
    text = swap(text, "new Promise<T>(done=>{const wait=setTimeout(()=>done(fallback),milliseconds);wait.unref?.();})]);", "(unit.clock??systemClockV1).after(milliseconds).then(()=>fallback)]);")
    head = text.index("export async function obtainFleetUnitV1(")
    tail = text.index("\n}\n", head)
    body = text[head:tail]
    body = swap(body, "const policy={...fleet.claim,...overrides},started=Date.now(),", "const policy={...fleet.claim,...overrides},{now}=unit.clock??systemClockV1,started=now(),")
    write(path, text[:head] + body.replace("Date.now()", "now()") + text[tail:])


BOUNDS = """
function controlledClock(){
 let at=0;const due:{at:number;run:()=>void}[]=[];
 const after=(milliseconds:number)=>new Promise<void>(run=>{due.push({at:at+milliseconds,run});});
 return{now:()=>at,after,async advance(milliseconds:number){at+=milliseconds;for(const row of due.filter(row=>row.at<=at)){due.splice(due.indexOf(row),1);row.run();}for(let turn=0;turn<5;turn++)await new Promise(done=>setImmediate(done));}};
}
/** 🔌️ A client whose calls never get an answer and whose deadlines run on the given clock. */
function silentClient(label:string,clock:ReturnType<typeof controlledClock>,contract:Record<string,string>={}){
 const settings=readFleetSettingsV1(directory(label),{SEMIO_REMOTE_CACHE_ENDPOINT:"http://127.0.0.1:1",SEMIO_REMOTE_CACHE_INSTANCE:"main",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_TOKEN:"t",SEMIO_REMOTE_CACHE_RETRIES:"0",...contract})!;
 return createFleetClientV1(settings,{fetch:((_url:unknown,init?:RequestInit)=>new Promise((_,fail)=>init!.signal!.addEventListener("abort",()=>fail(init!.signal!.reason)))) as typeof fetch,deadline:(milliseconds,_signal,work)=>{const controller=new AbortController();void clock.after(milliseconds).then(()=>controller.abort(new DOMException("timed out","TimeoutError")));return work(controller.signal);}});
}
async function decidesAt(clock:ReturnType<typeof controlledClock>,work:Promise<unknown>,milliseconds:number){
 let answer:unknown;void work.then(value=>{answer=value;});
 await clock.advance(0);await clock.advance(milliseconds-1);expect(answer,"nothing is decided one millisecond early").toBeUndefined();
 await clock.advance(1);expect(answer,"the decision comes at "+milliseconds+" ms").toBeDefined();
 return answer;
}

test("a parked unit whose claim is never answered is given up at the park bound of 5000 ms, not earlier and not later",async()=>{
 const clock=controlledClock();let claims=0;
 const client={claim:()=>++claims===1?Promise.resolve({state:"granted"}):new Promise(()=>{}),release:async()=>{},renew:async()=>"granted"} as unknown as FleetUnitV1["client"];
 const hold=(await holdFleetKeyV1({client,key:"k",owner:"o",root:directory("park"),clock} as unknown as FleetUnitV1))!;
 await hold.park();
 expect(fleet.claim.parkMaximumMilliseconds).toBe(5000);
 expect(await decidesAt(clock,hold.resume(),5000)).toBe("lost");
 hold.stop();
});

test("an unanswered lookup is given up at the lookup deadline of 3000 ms, not earlier and not later",async()=>{
 const clock=controlledClock();
 expect(fleet.timeouts.lookupMilliseconds).toBe(3000);
 expect(await decidesAt(clock,silentClient("lookup",clock).getResult("a".repeat(64)),3000)).toBe("down");
});

test("the contract's timeout of 1000 ms cuts the lookup and the claim, and a longer one of 2000 ms leaves the claim its 1500 ms",async()=>{
 expect(fleet.timeouts.claimMilliseconds).toBe(1500);
 for(const [seconds,lookup,claim] of [["1",1000,1000],["2",2000,1500]] as const){
  const first=controlledClock(),second=controlledClock(),contract={SEMIO_REMOTE_CACHE_TIMEOUT_SECONDS:seconds};
  expect(await decidesAt(first,silentClient("contract-lookup-"+seconds,first,contract).getResult("a".repeat(64)),lookup)).toBe("down");
  expect(await decidesAt(second,silentClient("contract-claim-"+seconds,second,contract).claim("a".repeat(64),"o",1000),claim)).toEqual({state:"unavailable",fault:"down"});
 }
});

test("a claim of a holder that never renews passes to the next one when its time to live of 30000 ms ends, not earlier and not later",()=>{
 let at=1_000_000;const table=createClaimTableV1({now:()=>at}),take=(owner:string)=>table.claim("main","ac","a".repeat(64),{owner,ttlMilliseconds:fleet.claim.ttlMilliseconds}).state;
 expect(fleet.claim.ttlMilliseconds).toBe(30000);expect(take("dead")).toBe("granted");
 at+=29999;expect(take("next")).toBe("held");
 at+=1;expect(take("next")).toBe("granted");
});

test("a holder that never delivers is overtaken at the wait bound of 30000 ms, not earlier and not later",async()=>{
 const clock=controlledClock(),asked:number[]=[];
 const client={getResult:async()=>"miss",claimsUsable:()=>true,claim:async()=>({state:"held",by:"slow:1:aa",untilMilliseconds:0,expectedMilliseconds:1000}),await:(_key:string,milliseconds:number)=>{asked.push(milliseconds);return clock.after(milliseconds).then(()=>"timeout" as const);}} as unknown as FleetUnitV1["client"];
 const unit={client,key:"b".repeat(64),owner:"o",root:directory("overtaken"),slot:"c".repeat(64),clock} as unknown as FleetUnitV1;
 expect(fleet.claim.minimumWaitMilliseconds).toBe(30000);
 expect(await decidesAt(clock,obtainFleetUnitV1(unit,()=>{}),30000)).toMatchObject({outcome:"compile",reason:"holder-slow",waitedMs:30000});
 expect(asked).toEqual([30000]);
});
"""


def fleet():
    """Splits the fleet file in the version of `blob-test-stage`, which already decides hit and miss without the clock."""
    source = read(f"{FLEET}/{TEST}")
    if "SEMIO_TEST_FLEET_DEADLINE_MILLISECONDS" not in source:
        raise SystemExit("the fleet file is not the one of blob-test-stage")
    source = swap(source, 'const hang=stretchedBudgetMillisecondsV1(suites.suites.find(suite=>suite.id==="cargo-unit-cache-processes")!.budgetMs);', 'const hang=processTestSuiteDeadlineMillisecondsV1(suites,"cargo-unit-cache-processes");')
    source = swap(source, "obtainFleetUnitV1,", "holdFleetKeyV1,obtainFleetUnitV1,")
    source = source.rstrip("\n") + "\n" + BOUNDS
    source = swap(source, 'import {parseRemoteCacheActionResultV1}', 'import {createClaimTableV1} from "../../../../../🏗️build/🌐️remote-cache/🎟️claims/🟦️.ts";\nimport {parseRemoteCacheActionResultV1}')
    doc = re.search(r"^/\*\* 🛰️.*\*/$", source, re.M).group(0)
    source = swap(source, doc + "\n", "")
    extra = deadline_import({"helper": "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🗂️suites/⏳️deadline/🟦️.ts", "table": ""})[:1]
    split(FLEET, source, {
        "📐️pure-contracts": ("/** 📐️ The contracts of the fleet tier that need no compiler: schemas, encodings, key components, counters, single client calls against stub servers and time bounds on a controlled clock. */", ["the schema is closed", "the preload of a session", "an encoded action result", "the counters are one byte", "a wrapper process that ends", "a remote hit claims its key", "with signed access", "a second upload that the server", "the key components of one unit", "the cache lists the action results", "a parked unit whose claim", "an unanswered lookup", "a claim of a holder that never renews", "the contract's timeout of 1000", "a holder that never delivers"]),
        "⏰️claims-and-deadlines": ("/** ⏰️ Claims, the contract's deadlines and the ride-through of the fleet client. */", ["claims: a holder that dies", "a fleet that fails once", "the contract's timeoutSeconds"]),
        "🖥️two-machines": ("/** 🖥️ Two machines at different paths, one after the other and at the same time. */", ["two machines at different paths", "two machines start the same"]),
        "⛔️refusing-server": ("/** ⛔️ A server that is down, denies or only reads. */", ["a server that is down"]),
        "🩹️faults": ("/** 🩹️ A damaged blob, a refused credential and a storage fault never fail a build. */", ["a blob that is corrupt", "a refusal is re-checked"]),
        "🌱️seeding": ("/** 🌱️ A warm machine seeds the fleet cache from its local hits. */", ["a machine that built before"]),
        "🧭️foreign-machines": ("/** 🧭️ Units that must not cross machines: another compiler build and an embedded path. */", ["a requester whose compiler build", "a unit that embeds its manifest"]),
    }, doc, ["process.env.", "Object.keys(process.env)", "afterAll("], extra)


def native_build():
    source = read(f"{NATIVE}/{TEST}")
    source = swap(source, "budgetMs:5000}", "budgetMs:hang}")
    for spelled in ("budgetMs:120000", "budgetMs: 120000"):
        source = source.replace(spelled, "budgetMs:hang")
    source = swap(source, "remainingMs:()=>60000-", "remainingMs:()=>hang-", 3)
    for spelled in ("timeout:10000", "timeout:60000"):
        source = source.replace(spelled, "timeout:hang")
    source = swap(source, "bodyMilliseconds:120000", "bodyMilliseconds:hang", 3)
    source = swap(source, "for(const vector of fixture.vectors){const name=`captured native artifacts: ${vector.id}`,body=async(checkpoint:()=>void)=>{", "const capturedArtifactBodyV1=(vector:any)=>async(checkpoint:()=>void)=>{")
    loop = re.search(r"\n\}\);\};if\(vector\.accepted\)test\(name,\(\)=>body\(\(\)=>undefined\),120000\);else registerIsolatedBuildTestV1\(import\.meta\.path,name,(\{[^}]*\{[^}]*\}\}),body,(/.*/u)\);\}\n", source)
    options, rejection = loop.groups()
    name = "const name=`captured native artifacts: ${vector.id}`;"
    source = source[:loop.start()] + "\n});};\n" + \
        "for(const vector of fixture.vectors.filter((row:any)=>row.accepted)){" + name + "test(name,()=>capturedArtifactBodyV1(vector)(()=>undefined));}\n" + \
        "for(const vector of fixture.vectors.filter((row:any)=>!row.accepted)){" + name + f"registerIsolatedBuildTestV1(import.meta.path,name,{options},capturedArtifactBodyV1(vector),{rejection});}}\n" + source[loop.end():]
    source = swap(source, 'const fixtureOutput = resolve(hermeticScratchRootV1("native-build")!);', 'process.env.SEMIO_OFFLOAD="never";\nconst hang=processTestSuiteDeadlineMillisecondsV1(suites,"native-artifacts");\nconst fixtureOutput = resolve(hermeticScratchRootV1("native-build")!);')
    extra = deadline_import({"helper": "../../../🧪️testing/🗂️suites/⏳️deadline/🟦️.ts", "table": "../../../🧪️testing/🗂️suites/🔣️.json"})
    split(NATIVE, source, {
        "⚖️receipt-laws": ("/** ⚖️ Laws of the artifact policy, the compiler provenance receipt and the diagnostics that need no Cargo build. */", ["completed Cargo provenance requires", "actual physical owner rechecks", "native artifact policy is explicit", "internal dep-info authority", "compiler dep-info", "compiler resource tracked", "in-place resource read", "actual compiler resource read", "completed compiler unit custody", "compiler failures retain", "compiler diagnostics stay", "a failing diagnostics log"]),
        "📸️captured-artifacts": ("/** 📸️ Accepted captures: what a build publishes while its sources and locks move. */", ["(row:any)=>row.accepted)"]),
        "🛑️capture-refusals": ("/** 🛑️ Refused and cancelled captures, each in an isolated child. */", ["(row:any)=>!row.accepted)", "compiler custody vectors are closed", "compiler custody runs after leases"]),
        "🎯️actual-cargo": ("/** 🎯️ Real Cargo behind the artifact capture and its publication oracle. */", ["actual Cargo artifact capture", "original Cargo publication oracle"]),
        "🔒️owned-lock": ("/** 🔒️ The owned resolver lock, declared deliverables and the remainder of the provenance deadline. */", ["actual Cargo retains the owned", "a build with declared deliverables", "capture provenance consumes"]),
    }, "/** 🧰️ What the native artifact test files share: fixtures, scratch roots, the reserved compiler storage and the captured-artifact body. */", ["process.env.", "const repository=", "const fixtureLeaseDirectory"], extra)
    cargo = f"{NATIVE}/🦀️cargo/{TEST}"
    text = read(cargo)
    text = swap(text, "env: { ...process.env, SEMIO_BUILD_MODE: mode }", 'env: { ...process.env, SEMIO_BUILD_MODE: mode, SEMIO_REPO_SELF_REINSTALL: "off" }')
    text = swap(text, 'scriptCompilerAdmissionControlV1(invocation,"law:storage",120000)', 'scriptCompilerAdmissionControlV1(invocation,"law:storage",processTestSuiteDeadlineMillisecondsV1(suites,"native-artifacts"))')
    text = swap(text, 'import policy from "./🧫️fixtures/🔣️.json" with { type: "json" };', 'import policy from "./🧫️fixtures/🔣️.json" with { type: "json" };\n' + "\n".join(move(line) for line in extra))
    write(cargo, text)


def deadline():
    helper = f"{PROCESS}/🧪️testing/🗂️suites/⏳️deadline/{TEST}"
    write(helper, """import {processTestSuiteRunBudgetV1,readProcessTestTableV1} from "../🟦️.ts";
import {stretchedBudgetMillisecondsV1} from "../../🎚️budget/⏲️contention/🟦️.ts";
import {refuseProcessV1} from "../../../📖️texts/🟦️.ts";

/** ⏳️ The hang guard of a test of one suite: the milliseconds its runner funds one file process with (the declared preparation plus the declared budget stretched by the contention `ratio`, this host's when none is given), so no test file names seconds of its own. */
export function processTestSuiteDeadlineMillisecondsV1(table:unknown,suite:string,ratio?:number):number{
 const row=readProcessTestTableV1(table).suites.find(entry=>entry.id===suite);
 if(!row)throw refuseProcessV1("invalid","testing.route-table-invalid");
 return processTestSuiteRunBudgetV1(row,stretchedBudgetMillisecondsV1(row.budgetMs,ratio));
}
""")
    law = f"{PROCESS}/🧪️testing/🗂️suites/🧪️tests/{TEST}"
    text = read(law)
    text = swap(text, 'import{runProcessTestSuiteV1}from"../🏃️run/🟦️.ts";', 'import{runProcessTestSuiteV1}from"../🏃️run/🟦️.ts";\nimport{processTestSuiteDeadlineMillisecondsV1}from"../⏳️deadline/🟦️.ts";\nimport contention from"../../🎚️budget/⏲️contention/🔣️.json"with{type:"json"};')
    text = text.rstrip("\n") + """

test("the hang guard of a suite is its preparation plus its budget stretched within the contention bounds and capped by the longest budget both schemas admit, agreeing with an independent Python reading, and an undeclared suite is refused",async()=>{
 const{table:declared,cases}=fixture.deadlines;
 const independent=JSON.parse(await captureOwnedCommandV1(python(),["-c","import json,math,sys\\nd=json.loads(sys.argv[1]);top=lambda path,name,field:json.load(open(path,encoding='utf-8'))['definitions'][name]['properties'][field]['maximum'];ceiling=min(top(sys.argv[2],'Suite','budgetMs'),top(sys.argv[3],'Selection','timeoutMilliseconds'));s={r['id']:r for r in d['table']['suites']};low,high=d['stretch']['minimumBasisPoints']/10000,d['stretch']['maximumBasisPoints']/10000\\nprint(json.dumps([s[c['suite']].get('preparationMs',0)+min(ceiling,math.ceil(s[c['suite']]['budgetMs']*min(high,max(low,c['ratio'])))) for c in d['cases']]))",JSON.stringify({table:declared,cases,stretch:contention.stretch}),schemaPath,join(owner,"🧪️testing/🟨️bun/📁️files/🧬️schema/🔣️.json")],owner,{output:{maximumBytes:65536,maximumLines:4}}))as number[];
 const actual=cases.map(row=>processTestSuiteDeadlineMillisecondsV1(declared,row.suite,row.ratio));
 expect(actual).toEqual(cases.map(row=>row.expected));
 expect(independent).toEqual(actual);
 expect(()=>processTestSuiteDeadlineMillisecondsV1(declared,"undeclared",1)).toThrow();
});
"""
    write(law, text)
    vectors = f"{PROCESS}/🧪️testing/🗂️suites/🧪️tests/🧫️fixtures/🔣️.json"
    text = read(vectors).rstrip()
    block = {"table": {"version": 1, "codeSuites": [], "helpers": [], "suites": [{"id": "plain", "budgetMs": 300000, "typecheck": "none", "files": ["a.ts"]}, {"id": "prepared", "budgetMs": 15000, "preparationMs": 60000, "typecheck": "none", "files": ["b.ts"]}]},
             "cases": [{"suite": "plain", "ratio": 0.2, "expected": 300000}, {"suite": "plain", "ratio": 1, "expected": 300000}, {"suite": "plain", "ratio": 3, "expected": 900000}, {"suite": "plain", "ratio": 50, "expected": 1800000}, {"suite": "prepared", "ratio": 2, "expected": 90000}]}
    assert text.endswith("}")
    write(vectors, text[:-1].rstrip() + ',\n "deadlines": ' + json.dumps(block, ensure_ascii=False) + "\n}\n")


def rows(text, old, new):
    """Replaces the one line that holds `old` by one line per entry of `new`, keeping indentation and the trailing comma."""
    lines = text.split("\n")
    at = [i for i, line in enumerate(lines) if old in line]
    if len(at) != 1:
        raise SystemExit(f"expected one line with {old!r}, found {len(at)}")
    line = lines[at[0]]
    indent, comma = line[:len(line) - len(line.lstrip())], "," if line.endswith(",") else ""
    out = [indent + row + ("," if i < len(new) - 1 else comma) for i, row in enumerate(new)]
    if not new and not comma:
        lines[at[0] - 1] = lines[at[0] - 1].rstrip(",")
    lines[at[0]:at[0] + 1] = out
    return "\n".join(lines)


def quoted(value):
    return json.dumps(value, ensure_ascii=False)


def made(folder):
    return sorted(path for path in written if path.startswith(folder + "/") and path.endswith(TEST) and "/🧰️kit/" not in path and "/🦀️cargo/" + TEST != path[len(folder):])


def tables():
    unit, native = made(UNIT), made(NATIVE)
    path = f"{CACHING}/🗂️suites/🔣️.json"
    write(path, rows(read(path), '"🦀️cargo/🗃️unit-cache/🧪️tests/🟦️.ts"', [quoted(p[len(CACHING) + 1:]) for p in unit]))
    path = f"{PROCESS}/🧪️testing/🗂️suites/🔣️.json"
    write(path, rows(read(path), '"📦️artifacts/🏗️native-build/🧪️tests/🟦️.ts"', [quoted(p[len(PROCESS) + 1:]) for p in native]))
    path = f"{FW}/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json"
    compiling = [p for p in unit if "/📐️pure-rules/" not in p and "/🎰️claim-queue/" not in p]
    write(path, rows(read(path), f'{UNIT}/{TEST}"', ['{"file": ' + quoted(p) + ', "managed": ["rust"], "conditions": ["cargo-orchestration-headroom"]}' for p in compiling]))
    path = f"{PROCESS}/🧪️testing/🎚️budget/🧪️tests/⏳️literal-deadlines/🔣️.json"
    text = read(path)
    for old in (UNIT, FLEET, NATIVE):
        if f'"{old[len(FW) + 1:]}/{TEST}":' in text:
            text = rows(text, f'"{old[len(FW) + 1:]}/{TEST}":', [])
    write(path, text)


def ledger():
    """Spawn counts per file as `scanToolSpawnsV1` reports them for the generated files."""
    path = f"{FW}/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧰️direct-tool-spawn/🧾️ledger/🔣️.json"
    counts = [("🎰️claim-queue", 3), ("🧰️kit", 1), ("🧾️publication", 2)]
    write(path, rows(read(path), f'{UNIT}/{TEST}","tool":"bun"', sorted('{"path":' + quoted(f"{UNIT}/{folder}/{TEST}") + f',"tool":"bun","form":"spawn","count":{count}}}' for folder, count in counts)))


def hermetic():
    """The residual host reads of the new native-build test sources, judged by the law's own Python reading."""
    law = f"{PROCESS}/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧼️hermetic"
    spec = importlib.util.spec_from_file_location("hermetic_reading", f"{CHECKOUT}/{law}/🐍️.py")
    reading = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(reading)
    path = f"{law}/🔣️.json"
    text = read(path)
    rules = json.loads(text)["rules"]
    tree = NATIVE.rsplit("/", 1)[0]
    found = {p[len(tree) + 1:]: reading.flagged(body, rules) for p, body in written.items() if p.startswith(NATIVE + "/") and p.endswith(".ts")}
    lines = text.split("\n")
    start = next(i for i, line in enumerate(lines) if line.strip().startswith('"🧪️tests/🟦️.ts": ['))
    end = next(i for i in range(start, len(lines)) if lines[i].strip() in ("]", "],"))
    indent, comma = lines[start][:len(lines[start]) - len(lines[start].lstrip())], "," if lines[end].endswith(",") else ""
    entries = [(name, ids) for name, ids in sorted(found.items()) if ids and f'"{name}"' not in text.replace('"🧪️tests/🟦️.ts"', "")]
    block = []
    for index, (name, ids) in enumerate(entries):
        block += [f"{indent}{quoted(name)}: ["] + [f"{indent}  {quoted(i)}" + ("," if n < len(ids) - 1 else "") for n, i in enumerate(ids)] + [indent + "]" + ("," if index < len(entries) - 1 else comma)]
    lines[start:end + 1] = block
    write(path, "\n".join(lines))
    print("hermetic", {name: ids for name, ids in found.items() if ids})


def manifest():
    stage = {"version": 1, "id": "split-tests-stage", "lane": "agent", "title": "The three slowest test files split by subject for parallel workers; hang guards come from the suite budget", "after": ["b7-2-source-stage", "blob-test-stage"], "bases": dict(sorted(bases.items())), "deletes": sorted(deleted)}
    json.dump(stage, open(STAGE + "/stage.json", "w", encoding="utf8"), ensure_ascii=False, indent=2)
    print("stage: written", len(written), "deleted", len(deleted), "longest path", max(len(CHECKOUT + "/" + p) for p in written))


def quickcheck():
    """The fixture project loads only the language library, so each compiler run is small; its limits come from the suite budget."""
    build = f"{FW}/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
    folder = f"{build}/🚉️land/🎭️stage-run/⚡️quickcheck/🧪️tests"
    path = f"{folder}/🔣️.json"
    text = read(path)
    text = swap(text, '"noEmit": true', '"noEmit": true, "lib": ["ESNext"], "types": [], "skipLibCheck": true') if '"noEmit": true' in text else swap(text, '"noEmit":true', '"noEmit":true,"lib":["ESNext"],"types":[],"skipLibCheck":true')
    write(path, text)
    path = f"{folder}/{TEST}"
    text = read(path)
    helper = os.path.relpath(f"{PROCESS}/🧪️testing/🗂️suites/⏳️deadline/{TEST}", folder)
    table = os.path.relpath(f"{build}/🗂️suites/🔣️.json", folder)
    text = swap(text, "},60000);", "},hang);", 2)
    text = swap(text, 'import fixture from "./🔣️.json" with {type:"json"};', 'import fixture from "./🔣️.json" with {type:"json"};\nimport {processTestSuiteDeadlineMillisecondsV1} from "' + helper + '";\nimport suites from "' + table + '" with {type:"json"};\n\nconst hang=processTestSuiteDeadlineMillisecondsV1(suites,"build-test-file");')
    write(path, text)


deadline()
clock_ports()
quickcheck()
unit_cache()
fleet()
native_build()
tables()
ledger()
hermetic()
manifest()
for path, text in written.items():
    print(path.split("unit-cache/")[-1].split("native-build/")[-1], text.count("\n"))
