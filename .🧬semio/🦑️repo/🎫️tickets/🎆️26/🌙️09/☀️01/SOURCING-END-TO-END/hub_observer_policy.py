"""🕰️ Bounded decision for a future owner-preserving readiness observer renewal."""

READINESS_TIMEOUT_STATUS=75
MAXIMUM_OBSERVER_SECONDS=21600
ABSOLUTE_READINESS_SECONDS=43200

def renewal_wait(status,owner_valid,attempt,remaining):
    if status!=READINESS_TIMEOUT_STATUS or not owner_valid or attempt!=0 or remaining<1:
        return 0
    return min(MAXIMUM_OBSERVER_SECONDS,int(remaining))

def supervise_continuations(launch,owner_valid,clock):
    deadline=clock()+ABSOLUTE_READINESS_SECONDS
    status=launch(0,MAXIMUM_OBSERVER_SECONDS)
    if status!=READINESS_TIMEOUT_STATUS:
        return status
    try:
        valid=owner_valid()
    except Exception:
        valid=False
    wait=renewal_wait(status,valid,0,deadline-clock())
    return launch(1,wait) if wait else status

def owner_identity_valid(pid,birth,log_identity,owner_alive,pid_marker,exit_marker,log,lock,read_birth):
    try:
        current=log.stat()
        return (pid>1 and owner_alive() and not exit_marker.exists() and not lock.exists()
                and pid_marker.read_text().strip()==str(pid)
                and (current.st_dev,current.st_ino)==log_identity and read_birth(pid)==birth)
    except Exception:
        return False

def timeout_receipt_valid(value,pid,birth,log_identity):
    return value=={"version":1,"kind":"readiness-timeout","ownerPid":pid,"ownerBirth":birth,"logDevice":log_identity[0],"logInode":log_identity[1]}

def authenticated_status(status,receipt,pid,birth,log_identity):
    if status==READINESS_TIMEOUT_STATUS and not timeout_receipt_valid(receipt,pid,birth,log_identity):
        return 1
    return status
