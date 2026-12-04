import {strict as assert} from "node:assert";
import {spawn} from "node:child_process";
import {mkdir, mkdtemp, readdir, stat, rm} from "node:fs/promises";
import {join, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Database} from "bun:sqlite";

type Outcome = {code: number | null; signal: NodeJS.Signals | null; out: string; err: string};
const modulePath = resolve("🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts");
const {acquireQueuedResourceLease, resourceLeasePathV1, resourceQueueClaimV1} = await import(pathToFileURL(modulePath).href);
const generated = join(import.meta.dir, "🗑️generated");
const binary = process.env.SEMIO_QUEUE_INTEROP_BINARY ??
    join(generated, "entry", "debug", "examples", process.platform === "win32" ? "lease-reader-interop.exe" : "lease-reader-interop");

/** 🗃️ Independently checks the real lock using the SQLite library in another process. */
function kernelProbe(database: string, mode: string) {
    const shared = mode === "shared";
    assert(shared || mode === "exclusive");
    const db = new Database(database, {readonly: shared, readwrite: !shared, create: false});
    try {
        db.exec("PRAGMA busy_timeout=0");
        db.exec(shared ? "BEGIN" : "BEGIN EXCLUSIVE");
        assert(db.query("SELECT resource FROM semio_resource_lease WHERE id=1").get());
        db.exec("ROLLBACK");
        console.log("available");
    } catch (error) {
        if (!/busy|locked/i.test(String(error))) throw error;
        console.log("busy");
    } finally {
        db.close();
    }
}

/** 🧑‍🔧 Runs the retained queued writer in its own process with controlled release. */
async function writer(directory: string, resource: string, owner: string) {
    let waiting = false;
    const lease = await acquireQueuedResourceLease({directory, resource, mode: "exclusive", owner,
        signal: new AbortController().signal, timeoutMs: 30000,
        onWait: () => { if (!waiting) { waiting = true; console.log("waiting"); } }});
    try {
        console.log("held");
        await new Response(Bun.stdin.stream()).text();
    } finally {
        lease.release();
    }
}

const [action, ...args] = process.argv.slice(2);
if (action === "--writer") {
    await writer(args[0]!, args[1]!, args[2]!);
} else if (action === "--kernel") {
    kernelProbe(args[0]!, args[1]!);
} else {
    assert.equal(action, undefined);
    await prove();
}

/** 🧪️ Runs two real fairness journeys under one isolated Store. */
async function prove() {
    const scratch = await mkdtemp(join(generated, "fq"));
    const directory = join(scratch, "l");
    const image = join(scratch, "i");
    await mkdir(directory); await mkdir(image);
    process.env.SEMIO_LEASE_REGISTRY_DIRECTORY = join(scratch, "r");
    delete process.env.SEMIO_LEASE_ORDER_POLICY;
    const resource = "native-fixed-image:" + image;
    const database = resourceLeasePathV1(directory, resource);
    const queue = database.replace(/\.sqlite$/, ".queue");
    const children = new Set<ReturnType<typeof start>>();
    const signal = new AbortController().signal;
    let holder: Awaited<ReturnType<typeof acquireQueuedResourceLease>> | undefined;

    function start(executable: string, argv: string[]) {
        const child = spawn(executable, argv, {stdio:["pipe","pipe","pipe"], env:process.env});
        let out = "", err = "", ended: Outcome | undefined;
        child.stdout.setEncoding("utf8").on("data", chunk => out += chunk);
        child.stderr.setEncoding("utf8").on("data", chunk => err += chunk);
        const result = new Promise<Outcome>((resolve, reject) => {
            child.once("error", reject);
            child.once("close", (code, signal) => resolve(ended = {code, signal, out, err}));
        });
        const running = {child, result, ended:() => ended, output:() => out, errors:() => err};
        children.add(running);
        return running;
    }

    async function waitFor(child: ReturnType<typeof start>, expression: RegExp) {
        const until = performance.now() + 7000;
        while (performance.now() < until) {
            const result = expression.exec(child.output());
            if (result) return result;
            assert(!child.ended(), "child stopped before " + expression + " " + child.errors());
            await Bun.sleep(15);
        }
        throw Error("timed out waiting for " + expression + " " + child.output() + child.errors());
    }

    async function finish(child: ReturnType<typeof start>, allowance = 6000) {
        let timer: ReturnType<typeof setTimeout>;
        try {
            return await Promise.race([child.result, new Promise<never>((_, reject) => {
                timer = setTimeout(() => reject(Error("child did not finish " + child.output() + child.errors())), allowance);
            })]);
        } finally { clearTimeout(timer!); }
    }

    async function close(child: ReturnType<typeof start>) {
        child.child.stdin.end("\n");
        const result = await finish(child);
        assert.equal(result.code, 0, result.err);
        assert.equal(result.signal, null);
    }

    const peer = (owner: string) => start(process.execPath, [import.meta.path, "--writer", directory, resource, owner]);
    const native = () => start(binary, [database, resource, "--queued-read"]);
    const hold = (owner: string) => acquireQueuedResourceLease({directory, resource, mode:"shared", sharedCohort:true,
        owner, signal, timeoutMs:5000});
    async function probe(path: string, mode: "shared" | "exclusive", expected: "available" | "busy") {
        const result = await finish(start(process.execPath, [import.meta.path, "--kernel", path, mode]));
        assert.equal(result.code, 0, result.err);
        assert.equal(result.out.trim(), expected);
    }

    async function noTicket(path: string) {
        await assert.rejects(() => stat(path), {code:"ENOENT"});
    }

    function claimOf(name: string) {
        const claim = resourceQueueClaimV1(directory, resource, name);
        return resourceLeasePathV1(claim.directory, claim.resource);
    }

    try {
        (await hold("provision")).release();
        const initialClaims = (await readdir(join(directory, "claims"))).sort();
        holder = await hold("initial-shared-holder");
        const firstWriter = peer("older-exclusive");
        await waitFor(firstWriter, /^waiting$/mu);
        const reader = native();
        const [, ticket] = await waitFor(reader, /^queued (.+)$/mu);
        assert((await readdir(queue)).includes(ticket!));
        await probe(database, "shared", "available");
        await Bun.sleep(250);
        assert(!reader.ended() && !/^held$/mu.test(reader.output()), "Rust overtook a waiting writer while SQLite admitted shared probes");
        holder.release(); holder = undefined;
        await waitFor(firstWriter, /^held$/mu);
        assert(!/^held$/mu.test(reader.output()), "Rust entered before the older exclusive writer");
        await probe(database, "shared", "busy");
        await close(firstWriter);
        await waitFor(reader, /^held$/mu);
        await probe(database, "exclusive", "busy");
        const nextWriter = peer("later-exclusive");
        await waitFor(nextWriter, /^waiting$/mu);
        assert(!/^held$/mu.test(nextWriter.output()));
        await close(reader);
        await noTicket(join(queue, ticket!));
        await noTicket(claimOf(ticket!));
        await waitFor(nextWriter, /^held$/mu);
        await close(nextWriter);
        assert.deepEqual(await readdir(queue), []);
        assert.deepEqual((await readdir(join(directory, "claims"))).sort(), initialClaims);

        holder = await hold("cancellation-shared-holder");
        const stillWaiting = peer("cancellation-predecessor");
        await waitFor(stillWaiting, /^waiting$/mu);
        const cancelled = native();
        const [, cancelledTicket] = await waitFor(cancelled, /^queued (.+)$/mu);
        await probe(claimOf(cancelledTicket!), "exclusive", "busy");
        const cancelledOutcome = await finish(cancelled, 12000);
        assert.notEqual(cancelledOutcome.code, 0);
        assert.equal(cancelledOutcome.signal, null);
        assert.match(cancelledOutcome.err, /Cancelled/u);
        assert(!/^held$/mu.test(cancelledOutcome.out));
        await noTicket(join(queue, cancelledTicket!));
        await noTicket(claimOf(cancelledTicket!));
        holder.release(); holder = undefined;
        await waitFor(stillWaiting, /^held$/mu);
        await close(stillWaiting);
        await probe(database, "exclusive", "available");
        assert.deepEqual(await readdir(queue), []);
        assert.deepEqual((await readdir(join(directory, "claims"))).sort(), initialClaims);
        console.log(JSON.stringify({version:1, sharedLockAttainableWhileQueued:true, olderWriterFirst:true,
            rustHeldDataLock:true, laterWriterWaited:true, deadlineCancelled:true, ticketsAndClaimsRetired:true}));
    } finally {
        holder?.release();
        for (const child of children) { if (!child.ended()) child.child.kill(); }
        await Promise.allSettled([...children].map(child => child.result));
        await rm(scratch, {recursive:true, force:true});
    }
}
