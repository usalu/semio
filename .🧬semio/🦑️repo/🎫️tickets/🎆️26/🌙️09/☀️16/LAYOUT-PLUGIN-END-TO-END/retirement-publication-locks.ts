import {readFileSync,writeFileSync} from "node:fs";
const rootPaths=["Cargo.lock","✏️s/Cargo.lock","🌎️hub/Cargo.lock","✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock","✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock","✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock"];
for(const path of rootPaths){
 const text=readFileSync(path,"utf8"),parts=text.split(/(?=\[\[package\]\]\n)/u),at=parts.findIndex(block=>block.startsWith('[[package]]\nname = "semio-plugin-composition-publication"\n'));
 if(at<0||!parts.some(block=>block.startsWith('[[package]]\nname = "semio-framework-value-native-decoding-loan"\n')))throw Error(`${path}: missing package`);
 const old=' "semio-framework-value-native-decoding",',next=' "semio-framework-value-native-decoding-loan",';
 if(!parts[at].includes(old)&&!parts[at].includes(next))throw Error(`${path}: missing edge`);
 parts[at]=parts[at].replace(old,next);const updated=parts.join("");Bun.TOML.parse(updated);writeFileSync(path,updated);console.log(path);
}
