import fs from "node:fs";
const slots=["baseColorTexture","metallicRoughnessTexture","normalTexture","occlusionTexture","emissiveTexture","clearcoatTexture","clearcoatRoughnessTexture","clearcoatNormalTexture","sheenColorTexture","sheenRoughnessTexture","transmissionTexture","thicknessTexture","specularTexture","specularColorTexture","iridescenceTexture","iridescenceThicknessTexture","anisotropyTexture"];
const cases=[0,1,16,31,32,87381,131071].map(mask=>({mask,slots:slots.filter((_,index)=>mask&(1<<index))}));
fs.writeFileSync('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🎨️material/binding-order.json',JSON.stringify({cases},null,2)+"\n");
