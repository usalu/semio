"""🔬 Compare all three-node refinement cases with an independent NetworkX oracle."""

import importlib
from itertools import combinations_with_replacement, product
from pathlib import Path
import sys
from unittest.mock import patch

import networkx as nx

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "🧰️framework").is_dir())
sys.path.insert(0, str(root))
visuals = importlib.import_module("🎓️teaching.🏛️architecture.🏢️nakagin.🎨️visuals.🐍️")
vertices = range(3)
directed = tuple(product(vertices, repeat=2))
undirected = tuple(combinations_with_replacement(vertices, 2))
relations = tuple(
    frozenset(pair for pair, keep in zip(undirected, mask) if keep)
    for mask in product((False, True), repeat=len(undirected))
)
pair_of = {edge: tuple(sorted(edge)) for edge in directed}

count = 0
for mask in product((False, True), repeat=len(directed)):
    edges = frozenset(edge for edge, keep in zip(directed, mask) if keep)
    graph = nx.DiGraph()
    graph.add_nodes_from(vertices)
    graph.add_edges_from(edges)
    components = tuple(component for component in nx.strongly_connected_components(graph) if len(component) > 1)
    refined = frozenset(edge for edge in edges if any(set(edge) <= component for component in components))
    pairs = frozenset(pair_of[edge] for edge in refined)
    for visible in relations:
        called = []

        def overlap(source, target):
            pair = pair_of[source, target]
            called.append(pair)
            return pair in visible

        result = [set(graph.successors(source)) for source in vertices]
        events = []
        with patch.object(visuals, "_projected_overlap", overlap):
            visuals._refine_occlusion_cycles(result, vertices, progress=events.append)
        actual = frozenset((source, target) for source in vertices for target in result[source])
        expected = (edges - refined) | {edge for edge in refined if pair_of[edge] in visible}
        assert actual == expected, (edges, visible, actual, expected)
        assert len(called) == len(pairs) and frozenset(called) == pairs
        assert events[-1] == {"phase": "occlusion-refine", "completed": len(refined), "total": len(refined)}
        count += 1

print(f"Verified {count:,} directed graph and symmetric overlap combinations")
