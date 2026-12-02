"""Independent oracle of what the generator output owners of one owner root depend on: whether an edit of one field of one contract changes any fact that `generatorOutputOwners(contracts, root, ...)` consults (which contracts concern the root: owned and either owned by the root or with an output whose producer, else the contract itself, is owned by the root; and of those contracts only the ownership, the owner path, the output roots, the producer of every output, and the target and the output paths where the contract or an output concerns the root). A contract that does not concern the root, added, removed or edited, changes nothing. Reads the fixture file (argv[1]) and prints, for every edit, whether the record of the owner stays valid."""
import copy
import json
import sys

fixture = json.load(open(sys.argv[1], encoding="utf8"))
root = fixture["owner"]


def concerns(contract):
    if contract.get("ownership") != "owned":
        return False
    if contract.get("ownerPath") == root:
        return True
    return any((output.get("producer") or contract).get("ownerPath") == root for output in contract.get("outputRoots", []))


def facts(contracts):
    seen = {"concerned": [cid for cid, contract in contracts.items() if concerns(contract)]}
    for cid in seen["concerned"]:
        contract = contracts[cid]
        seen[cid + ".ownership"] = contract.get("ownership")
        if contract.get("ownership") != "owned":
            continue
        seen[cid + ".ownerPath"] = contract.get("ownerPath")
        concerned = contract.get("ownerPath") == root
        if concerned:
            seen[cid + ".target"] = contract.get("target")
        seen[cid + ".outputs"] = len(contract.get("outputRoots", []))
        for index, output in enumerate(contract.get("outputRoots", [])):
            producer = output.get("producer")
            owner = producer if producer is not None else contract
            seen[f"{cid}.{index}.producer"] = None if producer is None else json.dumps(producer, sort_keys=True)[:0] or "set"
            seen[f"{cid}.{index}.owner"] = owner.get("ownerPath")
            if owner.get("ownerPath") == root:
                seen[f"{cid}.{index}.path"] = output.get("path")
                seen[f"{cid}.{index}.target"] = owner.get("target")
    return seen


def picked(selection, argument):
    chosen = []
    for cid, contract in fixture["contracts"].items():
        owned = contract.get("ownership") == "owned"
        if selection == "owned-by":
            ok = owned and contract.get("ownerPath") == argument
        elif selection == "native-consumed-by":
            ok = any(path in argument for path in contract.get("nativeConsumers", []))
        elif selection == "outputs-owned-by":
            ok = owned and (contract.get("ownerPath") == argument or any((output.get("producer") or contract).get("ownerPath") == argument for output in contract.get("outputRoots", [])))
        elif selection == "targets-of-project":
            ok = any(isinstance(target, str) and target.startswith(argument + ":") for target in (contract.get("target"), contract.get("previewTarget"), contract.get("checkTarget")))
        else:
            ok = owned and any(output.get("inclusion") == "ignored" and output.get("path") == argument for output in contract.get("outputRoots", []))
        if ok:
            chosen.append(cid)
    return chosen


before = facts(fixture["contracts"])
answers = []
for edit in fixture["edits"]:
    changed = copy.deepcopy(fixture["contracts"])
    changed[edit["id"]][edit["field"]] = edit["value"]
    answers.append(facts(changed) == before)
print(json.dumps({"holds": answers, "selections": [picked(item["selection"], item["argument"]) for item in fixture["selections"]]}))
