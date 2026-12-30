import {readFile} from "node:fs/promises";
const fixture=JSON.parse(await readFile(new URL("./emitter-leaf-rewrite-cases.json",import.meta.url),"utf8"));
const pairs=[["semio_os_kernel::os_vcs::io::binary::entity_identity::control::","semio_os_vcs_entity_identity::control::"],["semio_os_kernel::os_identity::","semio_os_identity::"],["semio_os_kernel::CHANNEL_VERSION","semio_os_channel::CHANNEL_VERSION"],["semio_os_kernel::admit_guest_channel_version","semio_os_channel::admit_guest_channel_version"]];
for(const row of fixture.cases){let actual=row.source;for(const [a,b] of pairs)actual=actual.replaceAll(a,b);if(actual!==row.expected)throw Error("rewrite mismatch")}
const parsed=Bun.TOML.parse('[dependencies]\nsemio-os-identity={path="../identity"}\n[dev-dependencies]\nsemio-os-kernel={workspace=true}\n') as any;
if(parsed.dependencies["semio-os-identity"].path!=="../identity"||parsed["dev-dependencies"]["semio-os-kernel"].workspace!==true)throw Error("TOML ownership mismatch");
console.log("independent rewrite and Bun TOML oracle passed");
