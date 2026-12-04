"""💤️ Oracle of the sleep-unless-aborted fixture on Python's asyncio: an asyncio.Event stands for the signal, a done callback for the listener; prints the outcome of every row as JSON for the comparison with `expected`."""
import asyncio,json,sys

async def play(row):
    aborted=asyncio.Event()
    listeners=set()
    if row["aborted"]:aborted.set()
    ended="timer"
    for turn in range(row["turns"]):
        last=turn==row["turns"]-1
        woken=asyncio.Event()
        loop=asyncio.get_running_loop()
        handles=[]
        if last and row["abortAfterMilliseconds"] is not None:handles.append(loop.call_later(row["abortAfterMilliseconds"]/1000,aborted.set))
        if row["wakeAfterMilliseconds"] is not None:handles.append(loop.call_later(row["wakeAfterMilliseconds"]/1000,woken.set))
        waits={asyncio.ensure_future(aborted.wait()):"abort",asyncio.ensure_future(woken.wait()):"wake"}
        if row["milliseconds"] is not None:waits[asyncio.ensure_future(asyncio.sleep(row["milliseconds"]/1000))]="timer"
        listener=object();listeners.add(listener)
        done,pending=await asyncio.wait(waits,return_when=asyncio.FIRST_COMPLETED)
        for task in pending:task.cancel()
        for handle in handles:handle.cancel()
        listeners.discard(listener)
        ended="abort" if aborted.is_set() else "wake" if woken.is_set() else waits[next(iter(done))]
    return {"endedBy":ended,"listenersLeft":len(listeners)}

document=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps([{"name":row["name"],"actual":asyncio.run(play(row)),"expected":row["expected"]} for row in document["rows"]]))
