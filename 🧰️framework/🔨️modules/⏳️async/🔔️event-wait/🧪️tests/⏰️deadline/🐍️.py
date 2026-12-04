"""⏰️ Oracle of the with-deadline fixture on Python's asyncio: `asyncio.wait_for` stands for the deadline, an asyncio.Event for the outer signal and a set for its listeners; prints the outcome of every row as JSON for the comparison with `expected`."""
import asyncio,json,sys

async def play(row):
    outer=asyncio.Event()
    listeners=set()
    if row["aborted"]:outer.set()
    ended="work"
    for turn in range(row["turns"]):
        last=turn==row["turns"]-1
        loop=asyncio.get_running_loop()
        handle=loop.call_later(row["abortAfterMilliseconds"]/1000,outer.set) if last and row["abortAfterMilliseconds"] is not None else None
        async def work():
            if row["workMilliseconds"] is None:await asyncio.Event().wait()
            else:await asyncio.sleep(row["workMilliseconds"]/1000)
        listener=object()
        if not outer.is_set():listeners.add(listener)
        racing=asyncio.ensure_future(work());aborting=asyncio.ensure_future(outer.wait())
        try:
            done,_=await asyncio.wait({racing,aborting},timeout=None if row["deadlineMilliseconds"] is None else row["deadlineMilliseconds"]/1000,return_when=asyncio.FIRST_COMPLETED)
            ended="abort" if aborting in done else "work" if racing in done else "timeout"
        finally:
            for task in (racing,aborting):task.cancel()
            if handle is not None:handle.cancel()
            listeners.discard(listener)
    return {"endedBy":ended,"listenersLeft":len(listeners)}

document=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps([{"name":row["name"],"actual":asyncio.run(play(row)),"expected":row["expected"]} for row in document["rows"]]))
