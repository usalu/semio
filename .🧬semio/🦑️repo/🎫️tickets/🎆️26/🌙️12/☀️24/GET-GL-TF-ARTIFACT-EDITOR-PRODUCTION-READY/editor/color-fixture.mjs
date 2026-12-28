import * as THREE from "three";
import { writeFileSync } from "node:fs";

const colors = ["#000000", "#ffffff", "#336699", "#0a0b0c", "#7f8081", "#ff0001"].map((hex) => ({ hex, linear: new THREE.Color(hex).toArray() }));
writeFileSync(process.argv[2], JSON.stringify(colors) + "\n");
