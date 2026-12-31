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
    root.matrix.elements.forEach((value, index) => expect(value).toBeCloseTo(matrix[index]!, 12));
    expect(root.matrixAutoUpdate).toBe(false);
    const pose = worldInstanceRootPoseV1(matrix);
    writeWorldInstanceRootPose(root, { ...pose, position: [pose.position[0] + 3, pose.position[1] - 2, pose.position[2] + 1] });
    const expected = new Matrix4().makeTranslation(3, -2, 1).multiply(new Matrix4().fromArray(matrix));
    root.matrix.elements.forEach((value, index) => expect(value).toBeCloseTo(expected.elements[index]!, 12));
  });
});
