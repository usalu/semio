import json
from pathlib import Path


def test_schedule():
    schedule = json.loads(Path(__file__).with_name("schedule.json").read_text())
    active = {}
    waiting = []
    granted = []
    for action in schedule["actions"]:
        if "acquire" in action:
            waiting.append((action["acquire"], action["phase"]))
        else:
            del active[action["release"]]
        while waiting and (not active or all(phase == waiting[0][1] for phase in active.values())):
            name, phase = waiting.pop(0)
            active[name] = phase
            granted.append(name)
        assert len(set(active.values())) <= 1
    assert not active and not waiting
    assert granted == schedule["granted"]


if __name__ == "__main__":
    test_schedule()
