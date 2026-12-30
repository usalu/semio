"""🔉 Compare the reflection geometry and energy summaries with an independent shoebox simulator."""

import json
from pathlib import Path
import sys

import numpy as np
import pyroomacoustics as pra


def image_energy(case, order, band=0):
    """🪞 Read paths, reflection orders, and attenuation from the reference engine."""
    walls = {"left": "west", "right": "east", "front": "south", "back": "north", "floor": "floor", "ceiling": "ceiling"}
    materials = {label: pra.Material(case["boundaries"][wall][band]) for wall, label in walls.items()}
    room = pra.ShoeBox(case["dimensions"], materials=materials, max_order=order)
    room.add_source(case["source"])
    room.add_microphone_array(np.array(case["listener"]).reshape(3, 1))
    room.image_source_model()
    source = room.sources[0]
    distance = np.linalg.norm(source.images - np.array(case["listener"]).reshape(3, 1), axis=0)
    energy = source.damping[0] ** 2 / (4 * np.pi * distance ** 2)
    return distance, energy, source.orders


def metrics(distance, energy, orders, speed):
    """📊 Integrate path energies in the same relative time window as Studio."""
    elapsed = (distance - distance[orders == 0][0]) / speed
    direct = energy[orders == 0].sum()
    reflected = energy[orders > 0].sum()
    early50 = energy[elapsed <= 0.05].sum()
    early80 = energy[elapsed <= 0.08].sum()
    total = direct + reflected

    def ratio(early, late):
        return float(10 * np.log10(early / late)) if late > 0 else None

    return {
        "clarity50": ratio(early50, energy[elapsed > 0.05].sum()),
        "clarity80": ratio(early80, energy[elapsed > 0.08].sum()),
        "definition50": float(early50 / total),
        "directToReverberant": ratio(direct, reflected),
        "centreTime": float(np.dot(energy, elapsed) / total),
    }


def assert_metrics(actual, expected):
    """🧮 Check metric parity, allowing library single-precision attenuation rounding."""
    for key, value in expected.items():
        if value is None:
            assert actual[key] is None
        else:
            np.testing.assert_allclose(actual[key], value, atol=2e-6, rtol=2e-7, err_msg=key)


def compare_bands(case):
    """🎚 Compare each octave and the aggregate for different materials on every surface."""
    actual = case["specular"]
    spectra = []
    for band, band_result in enumerate(actual["bands"]):
        distance, energy, orders = image_energy(case, actual["maxOrder"], band)
        spectra.append(energy)
        assert_metrics(band_result, metrics(distance, energy, orders, case["speed"]))
    assert_metrics(actual["broadband"], metrics(distance, np.mean(spectra, axis=0), orders, case["speed"]))
    assert actual["pathCount"] == len(distance)
    return {"name": case["name"], "bands": len(spectra), "paths_per_band": len(distance)}


def compare(case):
    """🧪 Assert finite-order agreement and return the deliberately distinct model comparison."""
    if case["absorption"] is None:
        return compare_bands(case)
    distance, energy, orders = image_energy(case, 32)
    higher_distance, higher_energy, higher_orders = image_energy(case, 40)
    expected = sorted(zip(distance[orders <= 2], energy[orders <= 2]))
    actual = sorted((path["distance"], path["energy"]) for path in case["paths"])
    assert len(expected) == len(actual) == 25
    np.testing.assert_allclose(actual, expected, rtol=2e-6, atol=1e-10)
    truncated = metrics(distance, energy, orders, case["speed"])
    reference = metrics(higher_distance, higher_energy, higher_orders, case["speed"])
    assert_metrics(case["specular"]["broadband"], reference)
    for band in case["specular"]["bands"]:
        assert_metrics(band, reference)
    return {
        "name": case["name"],
        "matched_paths": len(actual),
        "reference_paths": len(higher_distance),
        "studio": case["metrics"],
        "image_order_32": truncated,
        "image_order_40": reference,
    }


for fixture in json.loads(Path(sys.argv[1]).read_text(encoding="utf-8")):
    print(json.dumps(compare(fixture), allow_nan=False))
