"""🔌 Qualify the exact action receipt over a signed native Repo MCP connection."""
from argparse import ArgumentParser
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
from queue import Empty, Queue
from subprocess import PIPE, Popen, TimeoutExpired
from threading import Thread
import json
import os
import sys
import tempfile

sys.dont_write_bytecode = True
spec = spec_from_file_location("receipt", Path(__file__).with_name("action-receipt-public.py"))
receipt = module_from_spec(spec)
spec.loader.exec_module(receipt)

FIELDS = {"action_key", "task"}
TOOL = "cache_status"


def stdout_lines(pipe, rows):
    for line in pipe:
        rows.put(line)
    rows.put(None)


def exchange(binary, diagnostics, control):
    outside = Path(tempfile.gettempdir()).resolve(strict=True)
    env = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_FLEET_FETCH": "off",
           "SEMIO_WORKSPACE_ROOT": str(receipt.ROOT)}
    for name in ("SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_SCRIPT_CAPABILITIES", "SEMIO_RUNTIME",
                 "SEMIO_REPO_SEAL", "SEMIO_KILL_LEDGER", "SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY",
                 "SEMIO_MACHINE_STATE_DIRECTORY"):
        env.pop(name, None)
    if outside.is_relative_to(receipt.ROOT):
        outside = receipt.ROOT.parent
    args = [binary, "--repo", receipt.ROOT, "mcp", "codex"]
    with Popen(args, cwd=outside, env=env, stdin=PIPE, stdout=PIPE, stderr=diagnostics,
               text=True, encoding="utf-8") as child:
        rows = Queue()
        Thread(target=stdout_lines, args=(child.stdout, rows), daemon=True).start()
        next_id = 1

        def request(method, params, notification=False):
            nonlocal next_id
            message = {"jsonrpc": "2.0", "method": method, "params": params}
            if not notification:
                message["id"] = next_id
                next_id += 1
            child.stdin.write(json.dumps(message) + "\n")
            child.stdin.flush()
            if notification:
                return None
            try:
                line = rows.get(timeout=15)
            except Empty:
                raise TimeoutError(f"{method} exceeded 15 seconds") from None
            receipt.require(line is not None, f"MCP closed before {method} reply")
            response = json.loads(line)
            receipt.require(response.get("id") == message["id"] and "result" in response,
                            f"unexpected {method} reply")
            return response["result"]

        try:
            initialized = request("initialize", {"protocolVersion": "2025-11-25", "capabilities": {},
                                  "clientInfo": {"name": "action-receipt-qualification", "version": "1"}})
            receipt.require(initialized["serverInfo"]["name"] == "repo", "unexpected MCP server")
            request("notifications/initialized", {}, notification=True)
            listed = request("tools/list", {})
            tool, = (item for item in listed["tools"] if item["name"] == TOOL)
            discovered = FIELDS & tool["inputSchema"]["properties"].keys()
            receipt.require(discovered == (set() if control else FIELDS), "incorrect receipt argument discovery")
            results = []
            cases = [(receipt.KEY, receipt.TASK, "matched")]
            if not control:
                cases += [(receipt.KEY, receipt.TASK + "-wrong", "missing"),
                          (receipt.ZERO, "fixture:absent", "missing")]
            for key, task, expected in cases:
                call = request("tools/call", {"name": TOOL, "arguments": {
                    "language": "en", "tool": "semio", "tasks": True,
                    "action_key": key, "task": task}})
                if control:
                    error = call["content"][0]["text"].partition("(accepted:")[0]
                    receipt.require(call.get("isError") is True
                                    and "unknown arguments: action_key, task" in error
                                    and "structuredContent" not in call, "expected pre-dispatch stale schema refusal")
                    return {"discovery": sorted(discovered), "control": "stale-schema"}
                result = call.get("structuredContent", {})
                receipt.require(not call.get("isError") and result.get("ok") and result.get("exitCode") == 0,
                                f"exact receipt command failed for {expected}")
                argv = result["command"]
                for word in ("cache", "status", "--json", "--tasks", "--action-key=" + key, "--task=" + task):
                    receipt.require(word in argv, f"exact receipt command missing {word}")
                expected_result = {"version": 1, "tool": "semio", "task": task, "key": key, "status": expected}
                receipt.require(result.get("data") == expected_result, f"unexpected exact receipt for {expected}")
                results.append(expected_result)
            return {"discovery": sorted(discovered), "checks": results}
        finally:
            child.stdin.close()
            try:
                child.wait(timeout=5)
            except TimeoutExpired:
                child.terminate()
                try:
                    child.wait(timeout=3)
                except TimeoutExpired:
                    child.kill()
                    child.wait()


def main():
    parser = ArgumentParser()
    for flag in ("producer", "source", "receipt"):
        parser.add_argument("--" + flag, required=True)
    parser.add_argument("--q4-control", action="store_true")
    args = parser.parse_args()
    receipt.require(not args.q4_control or (args.producer, args.source, args.receipt) == receipt.Q4,
                    "unexpected stale schema control")
    binary, digest, binary_stamp, signed, signed_stamp = receipt.authenticated_release(args)
    paths = receipt.fixture_paths()
    before = receipt.snapshot(paths)
    try:
        with tempfile.TemporaryFile(dir=receipt.TICKET / "🗑️generated", mode="w+") as diagnostics:
            try:
                result = exchange(binary, diagnostics, args.q4_control)
            except (TimeoutError, ValueError):
                diagnostics.seek(0)
                print(diagnostics.read()[-2500:], file=sys.stderr)
                raise
    finally:
        receipt.require(receipt.snapshot(paths) == before, "MCP qualification changed Products")
        receipt.require(receipt.stamp(binary.lstat()) == binary_stamp and receipt.stamp(signed.lstat()) == signed_stamp,
                        "signed release changed during MCP qualification")
    print(json.dumps({"producer": args.producer, "frontendSha256": digest, "productsUnchanged": True, **result}))


if __name__ == "__main__":
    main()
