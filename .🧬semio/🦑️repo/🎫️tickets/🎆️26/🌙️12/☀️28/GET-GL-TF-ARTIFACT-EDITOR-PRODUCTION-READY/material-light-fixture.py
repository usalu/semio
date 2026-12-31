import base64, json, struct, zlib
from pathlib import Path
root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🧫️fixtures")
positions = [-0.8,-0.6,0, 0.8,-0.6,0, 0,0.8,0]
normals = [0,0,1] * 3
uv0 = [0.1,0.1] * 3
uv1 = [0.49,0.1] * 3
parts = [positions, normals, uv0, uv1]
chunks = [struct.pack("<" + "f" * len(part), *part) for part in parts]
data = b"".join(chunks)
def chunk(kind, payload):
    return struct.pack(">I", len(payload)) + kind + payload + struct.pack(">I", zlib.crc32(kind + payload))
png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 2, 1, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(bytes([0, 255, 0, 0, 255, 0, 255, 0, 255]))) + chunk(b"IEND", b"")
uri = lambda kind, data: "data:" + kind + ";base64," + base64.b64encode(data).decode()
offsets = [0,36,72,96]
document = {
 "asset":{"version":"2.0","generator":"semio neutral material-light fixture"},
 "extensionsUsed":["KHR_texture_transform","KHR_materials_unlit","KHR_lights_punctual"],
 "extensions":{"KHR_lights_punctual":{"lights":[{"name":"Spot","type":"spot","color":[1,0.5,0.25],"intensity":12,"range":10,"spot":{"innerConeAngle":0.2,"outerConeAngle":0.6}}]}},
 "scene":0,"scenes":[{"nodes":[0,1,2]}],
 "nodes":[{"name":"Unlit","mesh":0,"translation":[-1,0,0]},{"name":"Lit","mesh":1,"translation":[1,0,0]},{"name":"SpotNode","translation":[0,0,3],"extensions":{"KHR_lights_punctual":{"light":0}}}],
 "meshes":[{"primitives":[{"attributes":{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2,"TEXCOORD_1":3},"material":i}]} for i in range(2)],
 "materials":[
  {"name":"UnlitMask","extensions":{"KHR_materials_unlit":{}},"pbrMetallicRoughness":{"baseColorFactor":[1,1,1,0.8],"baseColorTexture":{"index":0,"texCoord":0,"extensions":{"KHR_texture_transform":{"texCoord":1,"offset":[0.4375,0.125],"rotation":0.5,"scale":[0.5,0.75]}}}},"alphaMode":"MASK","alphaCutoff":0.4,"doubleSided":True},
  {"name":"LitBlend","pbrMetallicRoughness":{"baseColorFactor":[0.8,0.4,0.2,0.6],"baseColorTexture":{"index":0},"metallicFactor":0.2,"roughnessFactor":0.7},"alphaMode":"BLEND"}],
 "textures":[{"source":0,"sampler":0}],"samplers":[{"magFilter":9728,"minFilter":9728}],"images":[{"uri":uri("image/png",png)}],
 "buffers":[{"uri":uri("application/octet-stream",data),"byteLength":len(data)}],
 "bufferViews":[{"buffer":0,"byteOffset":offset,"byteLength":len(part),"target":34962} for offset,part in zip(offsets,chunks)],
 "accessors":[{"bufferView":i,"componentType":5126,"count":3,"type":kind,**({"min":[-0.8,-0.6,0],"max":[0.8,0.8,0]} if i==0 else {})} for i,kind in enumerate(["VEC3","VEC3","VEC2","VEC2"])]
}
(root/"material-light.gltf").write_text(json.dumps(document,indent=2)+"\n")
