import {cargoCompilerIntermediatePathsV1,cargoCompilerUnitPathsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️path-envelope/🟦️.ts";
import {canonicalRootsV1,laneDirectoryV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️path-envelope/📐️budget/🟦️.ts";
const d=laneDirectoryV1(canonicalRootsV1()[0]!),n="semio-s-artifact-norm-en1998-schema-formulas-catalogue-evaluators";
const u={packageName:n,name:n.replaceAll("-","_"),platform:null,profileName:"prototype",kind:"library",operation:"build"};
const a=cargoCompilerIntermediatePathsV1(d,[u],"posix"),b=[...cargoCompilerUnitPathsV1(d,u as never,"posix")];
console.log(d.length,Math.max(...a.map(x=>x.length)),Math.max(...b.map(x=>x.length)));
console.log([...a].sort((x,y)=>y.length-x.length)[0]);
