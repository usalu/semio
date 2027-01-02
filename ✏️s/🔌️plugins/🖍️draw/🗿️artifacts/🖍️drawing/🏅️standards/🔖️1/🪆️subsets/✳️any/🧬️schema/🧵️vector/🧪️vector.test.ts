import { deepStrictEqual } from "node:assert";
import test from "node:test";
import { Matrix3 } from "three";
import { testDrawingVectorSource } from "./🧪️tests";

test("the borrowed drawing graph preserves authored vector descriptors", () => {
    testDrawingVectorSource({
        equal(actual, expected) {
            try {
                deepStrictEqual(actual, expected);
                return true;
            } catch {
                return false;
            }
        },
        affine({ x, y, rotation, scaleX, scaleY, shear }) {
            const cos = Math.cos(rotation), sin = Math.sin(rotation);
            const placement = new Matrix3().set(cos, -sin, x, sin, cos, y, 0, 0, 1);
            const basis = new Matrix3().set(scaleX, shear, 0, 0, scaleY, 0, 0, 0, 1);
            const columns = placement.multiply(basis).elements;
            return [columns[0]!, columns[1]!, columns[3]!, columns[4]!, columns[6]!, columns[7]!];
        },
    });
});
