"""🧪 Exercise exclusive drain and sticky hold using separate scratch processes."""

import multiprocessing
import os
from pathlib import Path
import tempfile


def writer(root, entered, proceed):
    """✍️ The test writer acquires the same exclusive boundary as hold activation."""
    root = Path(root)
    lock = root / "writer.lock"
    lock.open("xb").close()
    try:
        entered.set()
        if not proceed.wait(5):
            raise TimeoutError("test did not release its writer")
        if not (root / "publication-hold-fence.json").exists():
            with (root / "source.jsonl").open("ab") as journal:
                journal.write(b'{"operation":"put"}\n')
    finally:
        lock.unlink(missing_ok=True)


def acknowledge(root, prior=None):
    """🔒 Acknowledge only after exclusive ownership and durable latch creation."""
    if prior is not None and prior.is_alive():
        return False
    lock = root / "writer.lock"
    try:
        lock.open("xb").close()
    except FileExistsError:
        return False
    try:
        latch = root / "publication-hold-fence.json"
        with latch.open("xb") as file:
            file.write(b'{"version":1,"held":true}')
            file.flush()
            os.fsync(file.fileno())
        if os.name != "nt":
            directory = os.open(root, os.O_RDONLY)
            try:
                os.fsync(directory)
            finally:
                os.close(directory)
        return True
    finally:
        lock.unlink()


def main():
    """🔁 Require a new writer to observe the latch after the request is removed."""
    context = multiprocessing.get_context("spawn")
    with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated", prefix="owner-") as directory:
        root = Path(directory)
        request = root / "publication-hold.json"
        entered, proceed = context.Event(), context.Event()
        worker = context.Process(target=writer, args=(directory, entered, proceed))
        worker.start()
        try:
            assert entered.wait(5)
            request.write_text('{"version":1,"held":true}')
            assert not acknowledge(root)
            assert not (root / "publication-hold-fence.json").exists()
            (root / "writer.lock").unlink()
            with (root / "writer.lock").open("xb"):
                assert worker.is_alive()
            (root / "writer.lock").unlink()
            assert not acknowledge(root, worker)
            assert not (root / "publication-hold-fence.json").exists()
            proceed.set()
            worker.join(5)
            assert worker.exitcode == 0
        finally:
            if worker.is_alive():
                worker.terminate()
                worker.join(2)
        first = (root / "source.jsonl").read_bytes()
        assert first == b'{"operation":"put"}\n'
        assert acknowledge(root, worker)
        request.unlink()
        reentered = context.Event()
        restarted = context.Process(target=writer, args=(directory, reentered, proceed))
        restarted.start()
        restarted.join(5)
        if restarted.is_alive():
            restarted.terminate()
            restarted.join(2)
        assert restarted.exitcode == 0
        assert (root / "source.jsonl").read_bytes() == first
    print("Scratch process drain, stale-lock counterexample and persisted latch checks passed")


if __name__ == "__main__":
    main()
