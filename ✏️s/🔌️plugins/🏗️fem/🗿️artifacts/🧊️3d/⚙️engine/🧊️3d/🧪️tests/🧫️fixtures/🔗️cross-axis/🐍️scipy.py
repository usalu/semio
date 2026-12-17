"""Independent numpy/scipy oracle of the cross-axis conformity model: Tet4 stiffness, sparse assembly with
the restraints eliminated and a direct solve of the mesh the engine dumped, the engine's own tests then compare
its displacements to the ones written here.
Usage: python scipy.py <dump.json> <fixture.json>   (the dump is written by the ignored engine test
`dump_the_cross_axis_model_for_the_scipy_oracle`, run with SEMIO_CROSS_AXIS_DUMP=<dump.json>)."""
import json
import sys

import numpy as np
import scipy.sparse as sp
import scipy.sparse.linalg as spl


def tet_d(e, nu):
    f = e / ((1 + nu) * (1 - 2 * nu))
    d = np.zeros((6, 6))
    d[:3, :3] = f * nu
    for i in range(3):
        d[i, i] = f * (1 - nu)
        d[3 + i, 3 + i] = f * (1 - 2 * nu) / 2
    return d


def tet_b(xyz):
    m = np.hstack([np.ones((4, 1)), xyz])
    grads = np.linalg.inv(m)[1:, :].T
    volume = abs(np.linalg.det(m)) / 6
    bm = np.zeros((6, 12))
    for k in range(4):
        gx, gy, gz = grads[k]
        bm[0, 3 * k], bm[1, 3 * k + 1], bm[2, 3 * k + 2] = gx, gy, gz
        bm[3, 3 * k], bm[3, 3 * k + 1] = gy, gx
        bm[4, 3 * k + 1], bm[4, 3 * k + 2] = gz, gy
        bm[5, 3 * k], bm[5, 3 * k + 2] = gz, gx
    return bm, volume


def solve(model):
    pos = np.array(model["nodes"])
    d = tet_d(model["e"], model["nu"])
    n_dof = 3 * len(pos)
    rows, cols, vals = [], [], []
    for tet in model["tets"]:
        bm, volume = tet_b(pos[tet])
        ke = volume * bm.T @ d @ bm
        dofs = [3 * n + c for n in tet for c in range(3)]
        for a, da in enumerate(dofs):
            for b, db in enumerate(dofs):
                rows.append(da), cols.append(db), vals.append(ke[a, b])
    k = sp.csr_matrix((vals, (rows, cols)), shape=(n_dof, n_dof))
    force = np.zeros(n_dof)
    for node, dof, value in model["loads"]:
        force[3 * node + dof] += value
    fixed = np.unique([3 * node + dof for node, dof in model["fixed"] if dof < 3])
    free = np.setdiff1d(np.arange(n_dof), fixed)
    u = np.zeros(n_dof)
    u[free] = spl.spsolve(k[free][:, free].tocsc(), force[free])
    return u.reshape(-1, 3)


if __name__ == "__main__":
    with open(sys.argv[1], encoding="utf-8") as handle:
        model = json.load(handle)
    model["expected"] = solve(model).tolist()
    with open(sys.argv[2], "w", encoding="utf-8") as handle:
        json.dump(model, handle)
    print(len(model["nodes"]), "nodes", len(model["tets"]), "tets", "max |u|", float(np.abs(model["expected"]).max()))
