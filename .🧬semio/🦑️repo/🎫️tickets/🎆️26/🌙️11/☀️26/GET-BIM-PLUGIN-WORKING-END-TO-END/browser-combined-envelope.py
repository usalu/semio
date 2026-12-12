def decision(x):
    ready = all(x[key] for key in ("parent", "ancestry", "receipt", "live", "publisherReady"))
    stopped = x["runnerLive"] or x["cancelled"]
    enough = x["reserved"] >= x["service"] + x["smoke"] + x["margin"]
    demand = x["demandGrant"] >= x["requiredDemand"]
    return "accept" if ready and not stopped and enough and demand else "stop"
