"""🧩️ Oracle of the native prerequisites: networkx decides which graph generators precede a native build.

A generator is a prerequisite of a build exactly when it is an ancestor of it in the directed graph of declared
owner relations, and it is scheduled in an earlier topological generation.

@see https://networkx.org/documentation/stable/reference/algorithms/dag.html
@see ../../🧫️fixtures/🧩️native-prerequisites/🔣️.json
"""

import json

import networkx
from semio_repo_test import Adapter, Outcome

CORPUS = "shared://🧩️native-prerequisites/🔣️.json"


def scheduled(selections):
    produced = {}
    for row in selections:
        graph = networkx.DiGraph()
        for generator in row["required"]:
            graph.add_edge(generator, row["target"])
        generations = {node: index for index, layer in enumerate(networkx.topological_generations(graph)) for node in layer}
        ancestors = networkx.ancestors(graph, row["target"])
        produced[row["target"]] = sorted(generator for generator in row["required"] if generator in ancestors and generations[generator] < generations[row["target"]])
    return Outcome(produced)


def consumers(ctx):
    return scheduled(json.loads(ctx.input_bytes(CORPUS))["consumers"])


def owners(ctx):
    return scheduled([{"target": row["target"].split(":")[0] + ":build", "required": [row["target"]]} for row in json.loads(ctx.input_bytes(CORPUS))["owners"]])


def adapter():
    """🔮️ Oracle role only: networkx is the reference, the TypeScript adapter exercises the preparation inference."""
    return Adapter("python").oracle("component-with-a-transitive-graph-owner", consumers).oracle("each-graph-owner-compiles-independently", owners)
