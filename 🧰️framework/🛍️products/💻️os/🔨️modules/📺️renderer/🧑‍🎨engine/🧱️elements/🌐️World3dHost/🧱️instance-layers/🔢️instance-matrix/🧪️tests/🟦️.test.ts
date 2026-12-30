import { describe, expect, it } from "vitest";
import { Matrix4, Object3D } from "@semio-tech/ui-react";
import fixture from "./🔣️.json";
import { bindWorldInstanceRootMatrix, worldInstanceRootPoseV1, worldMatrixMirrors, writeWorldInstanceRootPose } from "../🟦️.ts";

describe("instance matrix", () => {
  it("agrees with Three on handedness and decomposes a mirrored transform", () => {
    expect(worldMatrixMirrors(fixture.matrix)).toBe(new Matrix4().fromArray(fixture.matrix).determinant() < 0);
    expect(worldMatrixMirrors(fixture.matrix)).toBe(fixture.mirrors);
    const root = new Object3D();
    writeWorldInstanceRootPose(root, worldInstanceRootPoseV1(fixture.matrix));
    root.updateMatrix();
    root.matrix.elements.forEach((value, index) => expect(value).toBeCloseTo(fixture.matrix[index]!));
  });
  it("retains shear on bind and preview restoration", () => {
    const matrix = [1, 0, 0, 0, 0.5, 1, 0, 0, 0, 0, 1, 0, 5, 6, 7, 1];
    const root = new Object3D();
    bindWorldInstanceRootMatrix(root, matrix);
    expect(root.matrix.elements).toEqual(matrix);
    writeWorldInstanceRootPose(root, worldInstanceRootPoseV1(matrix));
    expect(root.matrix.elements).toEqual(matrix);
    expect(root.matrixAutoUpdate).toBe(false);
  });
});
